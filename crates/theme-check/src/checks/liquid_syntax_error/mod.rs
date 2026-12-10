//! `checks/liquid-syntax-error/index.ts`

mod assign;
mod base;
pub mod block;
mod branch;
mod capture;
mod case;
mod comment;
mod content_for;
mod cycle;
mod decrement;
mod doc;
mod echo;
mod for_tag;
mod form;
mod if_tag;
mod include;
mod increment;
mod inline_comment;
mod javascript;
mod layout;
mod paginate;
mod partial;
mod raw;
mod render;
mod schema;
mod section;
mod sections;
mod style;
mod stylesheet;
mod tablerow;
mod unless;
pub mod utils;
mod variable;

use crate::context::{CheckDef, CheckResult, Context, Create, LiquidCheck, Severity};
use crate::visitor::walk;
use liquid_ast::{NodeKind, NodeRef, Span};
use liquid_parser::ParseError;
use std::collections::HashSet;

pub static LIQUID_SYNTAX_ERROR: CheckDef = CheckDef {
    code: "LiquidSyntaxError",
    name: "LiquidSyntaxError",
    aliases: &[],
    severity: Severity::Error,
    recommended: true,
    deprecated: false,
    schema: &[],
    create: Create::Liquid(create),
};

struct Check {
    /// `reportedUnknownLiquidBlockTags` (node addresses).
    reported_unknown: HashSet<usize>,
}

fn create<'a>(_cx: &mut Context<'a>) -> Option<Box<dyn LiquidCheck<'a> + 'a>> {
    Some(Box::new(Check {
        reported_unknown: HashSet::new(),
    }))
}

impl<'a> LiquidCheck<'a> for Check {
    fn kinds(&self) -> &'static [NodeKind] {
        &[]
    }

    fn start(&mut self, cx: &mut Context<'a>) -> CheckResult {
        match cx.file.liquid_only_ast() {
            Err(ref error) => {
                let source = cx.source();
                let handled = comment::check_comment_tag(error, cx, source)
                    || block::check_block_parser_error(error, cx, source)
                    || doc::check_doc_parser_error(error, cx, source)
                    || partial::check_partial_parser_error(error, cx, source)
                    || raw::check_raw_parser_error(error, cx, source)
                    || javascript::check_javascript_parser_error(error, cx, source);
                if !handled {
                    report_general_parser_error(error, cx, source);
                }
            }
            Ok(ref doc) => {
                for node in walk(NodeRef::Document(doc)) {
                    match node {
                        NodeRef::LiquidRawTag(node) => match &*node.name {
                            "comment" => comment::check_comment_raw_tag(node, cx),
                            "doc" => doc::check_doc_tag(node, cx),
                            "javascript" => javascript::check_javascript_tag(node, cx),
                            "schema" => schema::check_schema_tag(node, cx),
                            "style" => style::check_style_tag(node, cx),
                            "stylesheet" => stylesheet::check_stylesheet_tag(node, cx),
                            "raw" => raw::check_raw_tag(node, cx),
                            _ => {}
                        },
                        NodeRef::LiquidTag(node) => match &*node.name {
                            "#" => inline_comment::check_inline_comment_tag(node, cx),
                            "assign" => assign::check_assign_tag(node, cx),
                            "block" => block::check_block_tag(node, cx),
                            "break" | "continue" | "ifchanged" => {}
                            "capture" => capture::check_capture_tag(node, cx),
                            "case" => case::check_case_tag(node, cx),
                            "content_for" => content_for::check_content_for_tag(node, cx),
                            "cycle" => cycle::check_cycle_tag(node, cx),
                            "decrement" => decrement::check_decrement_tag(node, cx),
                            "echo" => echo::check_echo_tag(node, cx),
                            "form" => form::check_form_tag(node, cx),
                            "for" => for_tag::check_for_tag(node, cx),
                            "tablerow" => tablerow::check_tablerow_tag(node, cx),
                            "if" => if_tag::check_if_tag(node, cx),
                            "include" => include::check_include_tag(node, cx),
                            "increment" => increment::check_increment_tag(node, cx),
                            "layout" => layout::check_layout_tag(node, cx),
                            "paginate" => paginate::check_paginate_tag(node, cx),
                            "partial" => partial::check_partial_tag(node, cx),
                            "render" => render::check_render_tag(node, cx),
                            "section" => section::check_section_tag(node, cx),
                            "sections" => sections::check_sections_tag(node, cx),
                            "unless" => unless::check_unless_tag(node, cx),
                            // misplacedTagCheckers: branch keywords reach this path only when they
                            // are out of context.
                            "else" | "elsif" | "when" => {
                                branch::check_misplaced_branch_tag(node, cx)
                            }
                            _ => base::check_base_tag(node, cx, &mut self.reported_unknown),
                        },
                        NodeRef::LiquidBranch(node) => branch::check_branch_tag(node, cx),
                        NodeRef::LiquidVariableOutput(node) => {
                            variable::check_variable_output(node, cx)
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

fn resolve_unclosed_or_error_location(error: &ParseError, source: &str) -> (usize, usize) {
    if let Some(unclosed) = &error.unclosed {
        return (unclosed.start_tag.start, unclosed.start_tag.end);
    }
    utils::resolve_error_location(error, source)
}

fn non_empty_span(source: &str, start: usize, end: usize) -> Span {
    let end = if start == end && end < source.len() {
        start + source[start..].chars().next().map_or(0, char::len_utf8)
    } else {
        end
    };
    Span::new(start, end)
}

fn report_general_parser_error(error: &ParseError, cx: &mut Context, source: &str) {
    let msg = error.message.as_str();

    if let Some(tag) = msg
        .strip_prefix("Unclosed block tag '")
        .or_else(|| msg.strip_prefix("Unclosed raw tag '"))
        .and_then(|s| s.strip_suffix("' in {% liquid %} block"))
    {
        let (start, end) = utils::liquid_line_tag_location(source, tag)
            .unwrap_or_else(|| utils::resolve_error_location(error, source));
        cx.report(msg, Span::new(start, end));
        return;
    }

    let (start, end) = resolve_unclosed_or_error_location(error, source);
    if let Some(tag) = msg
        .strip_prefix("Attempting to end parsing before LiquidRawTag '")
        .and_then(|s| s.strip_suffix("' was closed"))
    {
        if matches!(tag, "schema" | "stylesheet" | "style")
            && utils::has_closing_tag_after(source, &format!("end{tag}"), start)
        {
            return;
        }
    }

    cx.report(msg, non_empty_span(source, start, end));
}
