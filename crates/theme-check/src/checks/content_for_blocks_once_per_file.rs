use crate::context::{CheckDef, CheckResult, Context, Create, LiquidCheck, Mode, Severity};
use crate::visitor::walk;
use liquid_ast::{Node, NodeKind, NodeRef};

const MESSAGE: &str =
    "Use only one {% content_for 'blocks' %} tag per file, even across conditional branches.";

pub static CONTENT_FOR_BLOCKS_ONCE_PER_FILE: CheckDef = CheckDef {
    code: "ContentForBlocksOncePerFile",
    name: "Prevent duplicate dynamic block tags",
    aliases: &[],
    severity: Severity::Error,
    recommended: true,
    deprecated: false,
    schema: &[],
    create: Create::Liquid(create),
};

struct Check;

fn create<'a>(cx: &mut Context<'a>) -> Option<Box<dyn LiquidCheck<'a> + 'a>> {
    if cx.mode() != Mode::Theme || !cx.source().contains("content_for") {
        return None;
    }

    let relative_path = cx.to_relative_path(cx.uri());
    if !relative_path.starts_with("sections/") && !relative_path.starts_with("blocks/") {
        return None;
    }

    Some(Box::new(Check))
}

impl<'a> LiquidCheck<'a> for Check {
    fn kinds(&self) -> &'static [NodeKind] {
        &[]
    }

    fn start(&mut self, cx: &mut Context<'a>) -> CheckResult {
        let Ok(ast) = cx.file.liquid_only_ast() else {
            return Ok(());
        };

        let mut tags: Vec<_> = walk(NodeRef::Document(&ast))
            .filter_map(|node| {
                let NodeRef::LiquidTag(tag) = node else {
                    return None;
                };
                let Some(Node::ContentForMarkup(markup)) = tag.markup.node() else {
                    return None;
                };
                (tag.name == "content_for" && markup.content_for_type.value == "blocks")
                    .then_some(tag.span)
            })
            .collect();

        tags.sort_unstable_by_key(|tag| tag.start);
        for tag in tags.into_iter().skip(1) {
            cx.report(MESSAGE, tag);
        }
        Ok(())
    }
}
