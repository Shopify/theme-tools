use crate::context::{
    CheckDef, CheckError, CheckResult, Context, Create, JsonCheck, Severity, TranslationPaths,
};
use crate::fixes::{Fix, Suggestion};
use crate::json::{visit_json, JsonKind, JsonNode, JsonRef, Lit, LiteralNode, PropertyNode};
use liquid_ast::Span;
use serde_json::Value;
use std::collections::HashMap;

pub static MATCHING_TRANSLATIONS: CheckDef = CheckDef {
    code: "MatchingTranslations",
    name: "Translation files should have the same keys",
    aliases: &[],
    severity: Severity::Error,
    recommended: true,
    deprecated: false,
    schema: &[],
    create: Create::Json(create),
};

const PLURALIZATION_KEYS: &[&str] = &["zero", "one", "two", "few", "many", "other"];

struct Check<'a> {
    ast: &'a JsonNode<'a>,
    is_schema_translation_file: bool,
    /// The default locale's paths, from `start`.
    default_translations: Option<&'a TranslationPaths>,
    /// The JS Set of missing translations: whether each of `default_translations`' paths is
    /// still missing in this file.
    missing: Vec<bool>,
    /// The path of the property that `enter` is on.
    path: String,
}

fn create<'a>(cx: &mut Context<'a>) -> Option<Box<dyn JsonCheck<'a> + 'a>> {
    let uri = cx.uri();
    let is_locale_file = cx.to_relative_path(uri).starts_with("locales/");
    let is_default = crate::path::has_extension(uri, ".default.json")
        || crate::path::has_extension(uri, ".default.schema.json");
    let ast = cx.file.json_ast()?;
    if !is_locale_file {
        return None;
    }
    if is_default {
        if crate::path::has_extension(uri, ".schema.json") {
            return None;
        }
        return Some(Box::new(RequireOther));
    }
    Some(Box::new(Check {
        ast,
        is_schema_translation_file: crate::path::has_extension(uri, ".schema.json"),
        default_translations: None,
        missing: Vec::new(),
        path: String::new(),
    }))
}

impl TranslationPaths {
    /// `new Set(jsonPaths(json))`, which throws like `jsonPaths`.
    fn new(json: Option<&Value>) -> Result<Self, CheckError> {
        let mut all = Vec::new();
        json_paths(json, &mut all, None)?;
        let mut paths = Vec::with_capacity(all.len());
        let mut index = HashMap::with_capacity(all.len());
        for path in all {
            if !index.contains_key(&path) {
                index.insert(path.clone(), paths.len());
                paths.push(path);
            }
        }
        Ok(TranslationPaths { paths, index })
    }
}

/// `jsonPaths(json)`: leaf paths, recursing into anything `typeof 'object'` (so `null` throws).
/// `prefix` is `None` at the top level (keys can be empty strings).
fn json_paths(
    json: Option<&Value>,
    out: &mut Vec<String>,
    prefix: Option<&str>,
) -> Result<(), CheckError> {
    let join = |key: &str| prefix.map_or_else(|| key.to_string(), |p| format!("{p}.{key}"));
    match json {
        None | Some(Value::Null) => {
            return Err(CheckError::new(
                "Cannot convert undefined or null to object",
            ))
        }
        Some(Value::Object(m)) => {
            for (k, v) in m {
                let path = join(k);
                match v {
                    Value::Object(_) | Value::Array(_) | Value::Null => {
                        json_paths(Some(v), out, Some(&path))?
                    }
                    _ => out.push(path),
                }
            }
        }
        Some(Value::Array(a)) => {
            for (i, v) in a.iter().enumerate() {
                let path = join(&i.to_string());
                match v {
                    Value::Object(_) | Value::Array(_) | Value::Null => {
                        json_paths(Some(v), out, Some(&path))?
                    }
                    _ => out.push(path),
                }
            }
        }
        // Object.keys of a string: one key per UTF-16 unit, each a one-char string leaf.
        Some(Value::String(s)) => {
            (0..s.encode_utf16().count()).for_each(|i| out.push(join(&i.to_string())))
        }
        Some(_) => {}
    }
    Ok(())
}

/// Checks the storefront default locale for pluralized entries without `other`.
/// The storefront falls back to `other` when a count has no matching plural
/// key, and raises when `other` is missing too.
struct RequireOther;

impl<'a> JsonCheck<'a> for RequireOther {
    fn kinds(&self) -> &'static [JsonKind] {
        &[JsonKind::Property]
    }

    fn enter(
        &mut self,
        node: JsonRef<'a>,
        ancestors: &[JsonRef<'a>],
        cx: &mut Context<'a>,
    ) -> CheckResult {
        let JsonRef::Property(prop) = node else {
            return Ok(());
        };
        let JsonNode::Object(value) = &prop.value else {
            return Ok(());
        };
        let is_pluralized = !value.children.is_empty()
            && value.children.iter().all(|child| {
                PLURALIZATION_KEYS.contains(&child.key.value.as_ref())
                    && matches!(
                        &child.value,
                        JsonNode::Literal(LiteralNode {
                            value: Lit::Str(_),
                            ..
                        })
                    )
            });
        if !is_pluralized
            || value
                .children
                .iter()
                .any(|child| child.key.value == "other")
            || ancestors.iter().any(|a| matches!(a, JsonRef::Array(_)))
        {
            return Ok(());
        }
        let mut path = String::new();
        object_path(&mut path, ancestors, prop);
        if is_external_path(&path) || path == "shopify" || path == "customer_accounts" {
            return Ok(());
        }
        cx.report(
            format!("The pluralized translation '{path}' is missing the 'other' key"),
            prop.span,
        );
        Ok(())
    }
}

/// `objectPath(ancestors.concat(node))`, in `out`: the keys of the properties down to `prop`,
/// joined by dots.
fn object_path(out: &mut String, ancestors: &[JsonRef<'_>], prop: &PropertyNode<'_>) {
    out.clear();
    for ancestor in ancestors {
        if let JsonRef::Property(p) = ancestor {
            out.push_str(&p.key.value);
            out.push('.');
        }
    }
    out.push_str(&prop.key.value);
}

fn is_external_path(path: &str) -> bool {
    path.starts_with("shopify.") || path.starts_with("customer_accounts.")
}

fn is_pluralization_path(path: &str) -> bool {
    PLURALIZATION_KEYS.iter().any(|k| path.ends_with(k))
}

/// The JS Map `nodesByPath` that the check fills as it visits the file: each property's path,
/// with the last property that has it, in the order that the first one was visited.
fn nodes_by_path<'a>(ast: &'a JsonNode<'a>) -> Vec<(String, &'a PropertyNode<'a>)> {
    let mut nodes: Vec<(String, &'a PropertyNode<'a>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut path = String::new();
    visit_json(ast.to_ref(), |node, ancestors, is_exit| {
        let (false, JsonRef::Property(prop)) = (is_exit, node) else {
            return;
        };
        object_path(&mut path, ancestors, prop);
        match index.get(&path) {
            Some(&i) => nodes[i].1 = prop,
            None => {
                index.insert(path.clone(), nodes.len());
                nodes.push((path.clone(), prop));
            }
        }
    });
    nodes
}

/// `closestTranslationKey(key)`: the node of the path sharing the most leading parts.
fn closest(nodes_by_path: &[(String, &PropertyNode)], ast: &JsonNode, key: &str) -> Span {
    let key_parts: Vec<&str> = key.split('.').collect();
    let mut best: Option<&PropertyNode> = None;
    let mut max = 0;
    for (path, node) in nodes_by_path {
        let common = path
            .split('.')
            .zip(&key_parts)
            .take_while(|(a, b)| a == *b)
            .count();
        if common > max {
            max = common;
            best = Some(node);
        }
    }
    // `nodesByPath.get(closestMatch ?? '') ?? ast` (a top-level `""` key has path '').
    best.or_else(|| {
        nodes_by_path
            .iter()
            .find(|(path, _)| path.is_empty())
            .map(|(_, node)| *node)
    })
    .map_or(ast.span(), |n| n.span)
}

impl<'a> JsonCheck<'a> for Check<'a> {
    fn kinds(&self) -> &'static [JsonKind] {
        &[JsonKind::Property]
    }

    fn start(&mut self, cx: &mut Context<'a>) -> CheckResult {
        let deps = cx.deps;
        let paths = if self.is_schema_translation_file {
            deps.default_schema_translation_paths
                .get_or_init(|| TranslationPaths::new(deps.default_schema_translations()))
        } else {
            deps.default_translation_paths
                .get_or_init(|| TranslationPaths::new(deps.default_translations()))
        };
        let paths = paths.as_ref().map_err(CheckError::clone)?;
        self.missing = vec![true; paths.paths.len()];
        self.default_translations = Some(paths);
        Ok(())
    }

    fn enter(
        &mut self,
        node: JsonRef<'a>,
        ancestors: &[JsonRef<'a>],
        cx: &mut Context<'a>,
    ) -> CheckResult {
        let (JsonRef::Property(prop), Some(defaults)) = (node, self.default_translations) else {
            return Ok(());
        };
        if defaults.paths.is_empty()
            || PLURALIZATION_KEYS.contains(&prop.key.value.as_ref())
            || !matches!(prop.value, JsonNode::Literal(_))
        {
            return Ok(());
        }
        object_path(&mut self.path, ancestors, prop);
        let path = self.path.as_str();
        if is_external_path(path) {
            return Ok(());
        }
        if let Some(&i) = defaults.index.get(path) {
            self.missing[i] = false;
            return Ok(());
        }
        let suggest = vec![Suggestion::new(
            "Delete unneeded translation key",
            Fix::json_remove(path),
        )];
        cx.report_with(
            format!("A default translation for '{path}' does not exist"),
            prop.span,
            None,
            Some(suggest),
        );
        Ok(())
    }

    fn end(&mut self, cx: &mut Context<'a>) -> CheckResult {
        let Some(defaults) = self.default_translations else {
            return Ok(());
        };
        let mut missing = defaults
            .paths
            .iter()
            .zip(&self.missing)
            .filter(|(path, &is_missing)| {
                is_missing && !is_pluralization_path(path) && !is_external_path(path)
            })
            .map(|(path, _)| path)
            .peekable();
        if missing.peek().is_none() {
            return Ok(());
        }
        let nodes_by_path = nodes_by_path(self.ast);
        for path in missing {
            let loc = closest(&nodes_by_path, self.ast, path);
            let fix = Fix::json_add(path.as_str(), Value::from("TODO"));
            cx.report_with(
                format!("The translation for '{path}' is missing"),
                loc,
                Some(fix),
                None,
            );
        }
        Ok(())
    }
}
