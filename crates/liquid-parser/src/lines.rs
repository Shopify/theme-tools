//! Port of `tags/liquid.ts` (line splitting) and `document/liquid-lines.ts`.

use std::borrow::Cow;

use liquid_ast::*;

use crate::markup::{MarkupParser, PResult};
use crate::parser::{
    base_markup, branch_markup, error, filter_children, finalize_branch, finish_tag,
    make_branch_named, make_branch_unnamed, make_raw_tag, make_tag, raw_markup_kind_for_tag, slice,
    text_node, Envelope, FilterMode, Parser,
};
use crate::raw_body::{find_raw_line_body_end, is_literal, rule_for};
use crate::tags::{self, TagKind};
use crate::{js_trim_end, js_trim_start, liquid_tag_name};

/// `LiquidLine`; strings are slices of the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LiquidLine<'a> {
    pub tag_name: &'a str,
    pub markup: &'a str,
    pub markup_offset: usize,
    pub name_offset: usize,
    pub line_end: usize,
}

/// `/^\w+\s*:/`
fn looks_like_named_argument(s: &str) -> bool {
    let word = s
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
        .count();
    word > 0 && js_trim_start(&s[word..]).starts_with(':')
}

/// `parseLines`
pub(crate) fn parse_lines(body: &str, body_start: usize) -> Vec<LiquidLine<'_>> {
    // Logical lines as (start in body, end in body): a line continues the previous one when
    // that ends with `,` and this one starts like a named argument.
    let mut joined: Vec<(usize, usize)> = Vec::new();
    let mut offset = 0;
    for raw_line in body.split('\n') {
        let end = offset + raw_line.len();
        let trimmed = js_trim_start(raw_line);
        match joined.last_mut() {
            Some(prev)
                if !trimmed.is_empty()
                    && js_trim_end(&body[prev.0..prev.1]).ends_with(',')
                    && looks_like_named_argument(trimmed) =>
            {
                prev.1 = end
            }
            _ => joined.push((offset, end)),
        }
        offset = end + 1;
    }

    let mut lines = Vec::new();
    for (s, e) in joined {
        let raw = &body[s..e];
        let start = body_start + s;
        let trimmed = js_trim_start(raw);
        if trimmed.is_empty() {
            continue;
        }
        let leading = raw.len() - trimmed.len();
        let line_end = match raw.rfind('\n') {
            None => start + js_trim_end(raw).len(),
            Some(nl) => start + nl + 1 + js_trim_end(&raw[nl + 1..]).len(),
        };
        let first_line = trimmed.split('\n').next().unwrap();
        let name_offset = start + leading;
        let (tag_name, markup, markup_offset) = if first_line.starts_with('#') {
            let after = &trimmed[1..];
            let markup = after.strip_prefix([' ', '\t']).unwrap_or(after);
            ("#", markup, name_offset + 1 + (after.len() - markup.len()))
        } else {
            let tag_name = liquid_tag_name(first_line);
            if tag_name.len() == first_line.len() && trimmed.len() == first_line.len() {
                (tag_name, "", name_offset + tag_name.len())
            } else {
                let rest = &trimmed[tag_name.len()..];
                let markup = js_trim_start(rest);
                (
                    tag_name,
                    markup,
                    name_offset + tag_name.len() + (rest.len() - markup.len()),
                )
            }
        };
        lines.push(LiquidLine {
            tag_name,
            markup,
            markup_offset,
            name_offset,
            line_end,
        });
    }
    lines
}

fn envelope_from_line<'a>(line: &LiquidLine<'a>) -> Envelope<'a> {
    Envelope {
        tag_name: line.tag_name,
        markup_string: line.markup,
        markup_offset: line.markup_offset,
        markup_end: line.markup_offset + line.markup.len(),
        trim_start: false,
        trim_end: false,
        start_tag: Span::new(line.name_offset, line.line_end),
    }
}

struct LineContext<'a> {
    lines: Vec<LiquidLine<'a>>,
    index: usize,
}

impl<'a> Parser<'a> {
    /// `liquidTag.parse`
    pub(crate) fn parse_liquid_tag_body(
        &mut self,
        m: &mut MarkupParser<'a>,
    ) -> PResult<Markup<'a>> {
        let (start, end) = m.body_context();
        let mut ctx = LineContext {
            lines: parse_lines(slice(self.source, start, end), start),
            index: 0,
        };
        let mut statements = Vec::with_capacity(ctx.lines.len());
        while ctx.index < ctx.lines.len() {
            ctx.index += 1;
            statements.push(self.parse_liquid_statement(&mut ctx)?);
        }
        Ok(Markup::Nodes(statements))
    }

    /// `parseLiquidStatement` for `ctx.lines[ctx.index - 1]`.
    fn parse_liquid_statement(&mut self, ctx: &mut LineContext<'a>) -> PResult<Node<'a>> {
        let line = ctx.lines[ctx.index - 1];
        let env = envelope_from_line(&line);
        let tag_name = line.tag_name;
        if tag_name == "#" {
            let markup = Markup::Str(Cow::Borrowed(env.markup_string));
            return Ok(Node::LiquidTag(make_tag(&env, markup, None, None, None)));
        }
        if tag_name.starts_with("end") {
            return Err(error(
                format!("Unexpected end tag '{tag_name}' in {{% liquid %}} block"),
                line.name_offset,
                line.line_end,
            ));
        }
        Ok(match tags::tag_for_name(tag_name) {
            None => Node::LiquidTag(make_tag(&env, base_markup(&env), None, None, None)),
            Some(TagKind::Tag) => {
                let markup = self.parse_tag_markup(tag_name, line.markup, line.markup_offset);
                Node::LiquidTag(finish_tag(&env, markup, None, None))
            }
            Some(TagKind::Block) => Node::LiquidTag(self.parse_line_block_tag(&env, ctx)?),
            Some(TagKind::Raw) => Node::LiquidRawTag(self.parse_line_raw_tag(&env, ctx)?),
        })
    }

    fn parse_line_block_tag(
        &mut self,
        env: &Envelope<'a>,
        ctx: &mut LineContext<'a>,
    ) -> PResult<LiquidTag<'a>> {
        let markup = self.parse_tag_markup(env.tag_name, env.markup_string, env.markup_offset);
        let (children, end_position) = self.nested(|p| {
            Ok(if tags::branches(env.tag_name).is_empty() {
                p.parse_line_block_body(env.tag_name, ctx)?
            } else {
                let (branches, end) = p.parse_line_branched_body(env.tag_name, ctx)?;
                (branches.into_iter().map(Node::LiquidBranch).collect(), end)
            })
        })?;
        let end = (end_position, false, false);
        Ok(finish_tag(env, markup, Some(children), Some(end)))
    }

    fn parse_line_raw_tag(
        &mut self,
        env: &Envelope<'a>,
        ctx: &mut LineContext<'a>,
    ) -> PResult<LiquidRawTag<'a>> {
        let tag_name = env.tag_name;
        let end_name = format!("end{tag_name}");
        let position_start = ctx.lines[ctx.index - 1].line_end;
        let content_start = position_start + 1;

        let lines = &ctx.lines;
        let rule = rule_for(tag_name).expect("raw tags have body rules");
        let end_index = find_raw_line_body_end(self.source, lines, ctx.index, tag_name, rule);
        let Some(end_index) = end_index else {
            let bsp = env.start_tag;
            return Err(error(
                format!("Unclosed raw tag '{tag_name}' in {{% liquid %}} block"),
                bsp.start,
                bsp.end,
            ));
        };

        let end_line = lines[end_index];
        let body_end = end_line.name_offset;
        let body = slice(self.source, content_start, body_end);
        // As in a raw tag outside `{% liquid %}`, a tag that parses Liquid in its body gets
        // Liquid nodes, and any other tag gets one text node. Here that Liquid is one
        // statement per line.
        let parses_liquid = !is_literal(tag_name);
        let nodes = if parses_liquid {
            self.nested(|p| p.parse_line_raw_body_statements(ctx, end_index))?
        } else if content_start < body_end {
            filter_children(
                self.source,
                FilterMode::Syntactic,
                vec![text_node(self.source, content_start, body_end)],
            )
        } else {
            Vec::new()
        };
        let raw = RawMarkup {
            kind: if parses_liquid {
                "text"
            } else {
                raw_markup_kind_for_tag(tag_name, body)
            },
            value: Cow::Borrowed(body),
            nodes,
            span: Span::new(position_start, body_end),
        };
        ctx.index = end_index + 1;
        let end = (
            Span::new(end_line.name_offset, end_line.name_offset + end_name.len()),
            false,
            false,
        );
        Ok(make_raw_tag(self.source, env, raw, end))
    }

    /// The statements of a raw tag's body, the lines before its `end` line at `end_index`.
    fn parse_line_raw_body_statements(
        &mut self,
        ctx: &LineContext<'a>,
        end_index: usize,
    ) -> PResult<Vec<Node<'a>>> {
        let mut body_ctx = LineContext {
            lines: ctx.lines[..end_index].to_vec(),
            index: ctx.index,
        };
        let mut statements = Vec::new();
        while body_ctx.index < body_ctx.lines.len() {
            body_ctx.index += 1;
            statements.push(self.parse_liquid_statement(&mut body_ctx)?);
        }
        Ok(statements)
    }

    fn unclosed_line_block(&self, parent: &str, ctx: &LineContext<'a>) -> PResult<usize> {
        if self.allow_unclosed_document_node {
            return Ok(ctx.lines.last().map_or(0, |l| l.line_end));
        }
        Err(error(
            format!("Unclosed block tag '{parent}' in {{% liquid %}} block"),
            0,
            0,
        ))
    }

    fn parse_line_block_body(
        &mut self,
        parent: &str,
        ctx: &mut LineContext<'a>,
    ) -> PResult<(Vec<Node<'a>>, Span)> {
        let mut children = Vec::new();
        while ctx.index < ctx.lines.len() {
            let line = ctx.lines[ctx.index];
            ctx.index += 1;
            if line.tag_name.strip_prefix("end") == Some(parent) {
                let end = Span::new(line.name_offset, line.name_offset + line.tag_name.len());
                return Ok((children, end));
            }
            children.push(self.parse_liquid_statement(ctx)?);
        }
        let end = self.unclosed_line_block(parent, ctx)?;
        Ok((children, Span::new(end, end)))
    }

    fn parse_line_branched_body(
        &mut self,
        parent: &str,
        ctx: &mut LineContext<'a>,
    ) -> PResult<(Vec<LiquidBranch<'a>>, Span)> {
        let allowed = tags::branches(parent);
        let mode = if self.parse_html {
            FilterMode::StripEdges
        } else {
            FilterMode::Syntactic
        };
        let body_start = if ctx.index > 0 {
            ctx.lines[ctx.index - 1].line_end
        } else {
            0
        };
        let mut branches = Vec::new();
        let mut current = make_branch_unnamed(body_start);
        let mut children = Vec::new();
        while ctx.index < ctx.lines.len() {
            let line = ctx.lines[ctx.index];
            ctx.index += 1;
            if line.tag_name.strip_prefix("end") == Some(parent) {
                finalize_branch(self.source, &mut current, children, line.name_offset, mode);
                branches.push(current);
                let end = Span::new(line.name_offset, line.name_offset + line.tag_name.len());
                return Ok((branches, end));
            }
            if tags::is_branch_name(line.tag_name) && allowed.contains(&line.tag_name) {
                finalize_branch(
                    self.source,
                    &mut current,
                    std::mem::take(&mut children),
                    line.name_offset,
                    mode,
                );
                branches.push(current);
                let env = envelope_from_line(&line);
                let markup =
                    branch_markup(self.source, line.tag_name, line.markup, line.markup_offset);
                current = make_branch_named(&env, markup);
                continue;
            }
            children.push(self.parse_liquid_statement(ctx)?);
        }
        let end = self.unclosed_line_block(parent, ctx)?;
        finalize_branch(self.source, &mut current, children, end, mode);
        branches.push(current);
        Ok((branches, Span::new(end, end)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_joins_lines() {
        let body = "\n  render 'a',\n    b: 1\n  # x\n  echo";
        let lines = parse_lines(body, 10);
        assert_eq!(lines.len(), 3);
        assert_eq!(
            (lines[0].tag_name, lines[0].markup),
            ("render", "'a',\n    b: 1")
        );
        assert_eq!(
            (
                lines[0].name_offset,
                lines[0].markup_offset,
                lines[0].line_end
            ),
            (13, 20, 33)
        );
        assert_eq!(
            (lines[1].tag_name, lines[1].markup, lines[1].markup_offset),
            ("#", "x", 38)
        );
        assert_eq!(
            (lines[2].tag_name, lines[2].markup, lines[2].markup_offset),
            ("echo", "", 46)
        );
    }
}
