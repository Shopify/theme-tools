use crate::context::{CheckDef, CheckResult, Context, Create, LiquidCheck, Severity};
use liquid_ast::{Document, Node, NodeKind, NodeRef, Span};
use liquid_parser::{Token, TokenType};

pub static STATIC_STYLESHEET_AND_JAVASCRIPT_TAGS: CheckDef = CheckDef {
    code: "StaticStylesheetAndJavascriptTags",
    name: "Reports non static stylesheet and javascript tags",
    aliases: &[],
    severity: Severity::Error,
    recommended: true,
    deprecated: false,
    schema: &[],
    create: Create::Liquid(create),
};

struct Check;

fn create<'a>(_cx: &mut Context<'a>) -> Option<Box<dyn LiquidCheck<'a> + 'a>> {
    Some(Box::new(Check))
}

impl<'a> LiquidCheck<'a> for Check {
    fn kinds(&self) -> &'static [NodeKind] {
        &[NodeKind::LiquidRawTag]
    }

    fn enter(&mut self, node: NodeRef<'a>, _: &[NodeRef<'a>], cx: &mut Context<'a>) -> CheckResult {
        let NodeRef::LiquidRawTag(tag) = node else {
            return Ok(());
        };
        let tag_type = match tag.name.as_ref() {
            "stylesheet" => "CSS",
            "javascript" => "JavaScript",
            _ => return Ok(()),
        };
        let body = tag.body.value.as_ref();
        if !body.contains("{{") && !body.contains("{%") {
            return Ok(());
        }
        let Some(doc) = parse_raw_body_liquid(body) else {
            return Ok(());
        };
        let body_offset = tag.body.span.start;
        for child in &doc.children {
            let liquid_type = match child {
                Node::LiquidVariableOutput(_) => "variable",
                Node::LiquidTag(_) | Node::LiquidRawTag(_) => "tag",
                _ => continue,
            };
            let p = child.span();
            cx.report(
                format!(
                    "Liquid {liquid_type} found in {tag_type} block. {{% {} %}} tags should only contain static {tag_type} code.",
                    tag.name
                ),
                Span::new(body_offset + p.start, body_offset + p.end),
            );
        }
        Ok(())
    }
}

fn parse_raw_body_liquid(body: &str) -> Option<Document<'_>> {
    if let Ok(doc) = liquid_parser::parse_liquid(body) {
        return Some(doc);
    }
    let open = find_unclosed_delimiter_start(&liquid_parser::tokenize(body))?;
    if open == 0 {
        return None;
    }
    liquid_parser::parse_liquid(&body[..open]).ok()
}

fn find_unclosed_delimiter_start(tokens: &[Token]) -> Option<usize> {
    for token in tokens.iter().rev() {
        match token.kind {
            TokenType::EndOfInput | TokenType::Text => continue,
            TokenType::LiquidVariableOutputOpen | TokenType::LiquidTagOpen => {
                return Some(token.start);
            }
            _ => return None,
        }
    }
    None
}
