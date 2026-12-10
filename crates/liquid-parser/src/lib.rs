//! A parser for Liquid HTML templates, the Liquid and HTML of Shopify themes.
//!
//! ```
//! let doc = liquid_parser::parse("{% if product %}<p>{{ product.title }}</p>{% endif %}")?;
//! assert_eq!(doc.children.len(), 1);
//! # Ok::<(), liquid_parser::ParseError>(())
//! ```
//!
//! Spans in the tree are byte offsets in the source.

pub use liquid_ast as ast;
use liquid_ast::{Document, Span};
use std::ops::Range;

mod html;
mod lines;
mod liquid_doc;
mod markup;
mod parser;
mod raw_body;
mod tags;
mod tokenizer;

// The port's internals, for theme-check. They aren't part of the API.
#[doc(hidden)]
pub use markup::{tokenize_markup, MarkupParser, MarkupToken, MarkupTokenType};
#[doc(hidden)]
pub use tags::{BUILTIN_TAGS, LOOP_NAMED_TAGS};
#[doc(hidden)]
pub use tokenizer::{tokenize, Token, TokenType};

/// The deepest the parsers nest: Liquid blocks and HTML elements, `{% liquid %}` blocks, and
/// markup brackets, ranges and `and`/`or` terms. Deeper input fails as if TS overflowed its stack,
/// where it gives up at about 976 `{% if %}`s, 1952 `<div>`s, 1000–3000 brackets or 10k–30k `or`
/// terms.
// ponytail: one limit for all, so 1000+ `or` terms fail here and not in TS. Count terms on their
// own if real themes have them.
#[doc(hidden)]
pub const MAX_DEPTH: usize = 1000;

/// Levels of nesting parsed on one stack, about 64 KB of it in a release build (1 MB in debug).
const LEVELS_PER_STACK: usize = 32;

/// `f` at `depth` levels of nesting. Every [`LEVELS_PER_STACK`] levels, it runs on a thread of its
/// own, so parsing deep templates doesn't overflow the caller's stack.
// ponytail: needs threads, so not wasm32-unknown-unknown. `stacker::maybe_grow` if it must run there.
pub(crate) fn grow_stack<T: Send>(depth: usize, f: impl FnOnce() -> T + Send) -> T {
    if depth % LEVELS_PER_STACK != 0 {
        return f();
    }
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(8 << 20)
            .spawn_scoped(s, f)
            .expect("spawn parser thread")
            .join()
            .unwrap_or_else(|e| std::panic::resume_unwind(e))
    })
}

/// Keys of TS `LiquidLiteralValues`.
#[doc(hidden)]
pub const LIQUID_LITERAL_KEYWORDS: &[&str] = &["nil", "null", "true", "false", "blank", "empty"];

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineColumn {
    /// 1-based.
    pub line: usize,
    /// 1-based, counted in UTF-16 code units (what TS reports).
    pub column: usize,
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loc {
    pub start: LineColumn,
    pub end: LineColumn,
}

/// Why a template doesn't parse.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseError {
    pub message: String,
    /// Where, in byte offsets.
    pub range: Range<usize>,
    /// The node the error says was never closed, if any. Boxed to keep `Result`s small.
    pub unclosed: Option<Box<Unclosed>>,
    /// TS's error class: `LiquidHTMLParsingError`, with `loc` set, or `RangeError` for too-deep
    /// input, without it.
    #[doc(hidden)]
    pub name: &'static str,
    /// TS's 1-based, UTF-16 `loc`.
    #[doc(hidden)]
    pub loc: Option<Loc>,
}

/// The node a parse error says was never closed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Unclosed {
    /// Its TS node type, such as `HtmlElement` or `LiquidTag`.
    pub kind: &'static str,
    /// As written in the template: `h{{ level }}` for `<h{{ level }}>`.
    pub name: String,
    /// Its opening tag, in byte offsets.
    pub start_tag: Range<usize>,
}

impl ParseError {
    pub(crate) fn liquid(message: String, start: usize, end: usize) -> Self {
        ParseError {
            name: "LiquidHTMLParsingError",
            message,
            range: start..end,
            unclosed: None,
            loc: None,
        }
    }

    /// Names the node this error says was never closed.
    pub(crate) fn unclosed(mut self, kind: &'static str, name: &str, start_tag: Span) -> Self {
        self.unclosed = Some(Box::new(Unclosed {
            kind,
            name: name.to_string(),
            start_tag: start_tag.start..start_tag.end,
        }));
        self
    }

    pub(crate) fn plain(message: String) -> Self {
        ParseError {
            name: "Error",
            message,
            range: 0..0,
            unclosed: None,
            loc: None,
        }
    }

    /// TS overflowing its stack.
    pub(crate) fn too_deep() -> Self {
        ParseError {
            name: "RangeError",
            ..Self::plain("Maximum call stack size exceeded".into())
        }
    }

    fn with_loc(mut self, source: &str) -> Self {
        if self.name == "LiquidHTMLParsingError" {
            self.loc = Some(Loc {
                start: line_column(source, self.range.start),
                end: line_column(source, self.range.end),
            });
        }
        self
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

/// The `line-column` package on a UTF-16 index clamped to `[0, len - 1]`; `1:1` for "".
fn line_column(source: &str, byte: usize) -> LineColumn {
    let byte = byte.min(source.len());
    let len16 = source.encode_utf16().count();
    if len16 == 0 {
        return LineColumn { line: 1, column: 1 };
    }
    let target = source[..byte].encode_utf16().count().min(len16 - 1);
    let (mut line, mut line_start, mut i) = (1, 0, 0);
    for c in source.chars() {
        if i >= target {
            break;
        }
        i += c.len_utf16();
        if c == '\n' {
            line += 1;
            line_start = i;
        }
    }
    LineColumn {
        line,
        column: target - line_start + 1,
    }
}

/// Parses a template's Liquid and HTML.
pub fn parse(source: &str) -> Result<Document<'_>, ParseError> {
    parser::parse_document(source, true, false).map_err(|e| e.with_loc(source))
}

/// Parses a template's Liquid only: its HTML stays text, and blocks may be left unclosed.
pub fn parse_liquid(source: &str) -> Result<Document<'_>, ParseError> {
    parser::parse_document(source, false, true).map_err(|e| e.with_loc(source))
}

/// Parses a template's Liquid only, requiring every Liquid block and delimiter to close.
pub fn parse_liquid_strict(source: &str) -> Result<Document<'_>, ParseError> {
    parser::parse_document(source, false, false).map_err(|e| e.with_loc(source))
}

/// JS `\s` / `String.prototype.trim` whitespace.
pub(crate) fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

pub(crate) fn js_trim(s: &str) -> &str {
    js_trim_end(js_trim_start(s))
}

fn is_ascii_js_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

// Byte loops for the ASCII whitespace; the char-based trim only runs on a non-ASCII edge.
pub(crate) fn js_trim_start(s: &str) -> &str {
    let s = &s[s
        .bytes()
        .position(|c| !is_ascii_js_space(c))
        .unwrap_or(s.len())..];
    if s.as_bytes().first().is_some_and(|c| *c >= 0x80) {
        s.trim_start_matches(is_js_space)
    } else {
        s
    }
}

pub(crate) fn js_trim_end(s: &str) -> &str {
    let s = &s[..s
        .bytes()
        .rposition(|c| !is_ascii_js_space(c))
        .map_or(0, |i| i + 1)];
    if s.as_bytes().last().is_some_and(|c| *c >= 0x80) {
        s.trim_end_matches(is_js_space)
    } else {
        s
    }
}

/// `s.search(/\s/)`
pub(crate) fn js_find_space(s: &str) -> Option<usize> {
    let i = s.bytes().position(|c| is_ascii_js_space(c) || c >= 0x80)?;
    if is_ascii_js_space(s.as_bytes()[i]) {
        Some(i)
    } else {
        s[i..].find(is_js_space).map(|j| i + j)
    }
}

pub(crate) fn starts_with_js_space(s: &str) -> bool {
    s.chars().next().is_some_and(is_js_space)
}

/// `s.indexOf(pat)` for an ASCII `pat`: memchr on its first byte, which beats the generic
/// substring searcher on these short patterns.
pub(crate) fn find_ascii(s: &str, pat: &str) -> Option<usize> {
    let (first, b) = (pat.as_bytes()[0] as char, s.as_bytes());
    let mut i = 0;
    while let Some(j) = s[i..].find(first) {
        if b[i + j..].starts_with(pat.as_bytes()) {
            return Some(i + j);
        }
        i += j + 1;
    }
    None
}

/// `/\{[{%]/.test(s)`
pub(crate) fn has_liquid_open(s: &str) -> bool {
    find_ascii(s, "{{").is_some() || find_ascii(s, "{%").is_some()
}

/// The first word of a tag body: `trimmed.slice(0, trimmed.search(/\s/))` after `trimStart`.
pub(crate) fn first_word(s: &str) -> &str {
    let t = js_trim_start(s);
    match js_find_space(t) {
        Some(i) => &t[..i],
        None => t,
    }
}

fn is_non_raw_tag_name(name: &str) -> bool {
    matches!(
        name,
        "assign"
            | "block"
            | "break"
            | "capture"
            | "case"
            | "content_for"
            | "continue"
            | "cycle"
            | "decrement"
            | "echo"
            | "else"
            | "elsif"
            | "endblock"
            | "endcapture"
            | "endcase"
            | "endcomment"
            | "enddoc"
            | "endfor"
            | "endform"
            | "endif"
            | "endifchanged"
            | "endjavascript"
            | "endpaginate"
            | "endpartial"
            | "endraw"
            | "endschema"
            | "endstyle"
            | "endstylesheet"
            | "endtablerow"
            | "endunless"
            | "for"
            | "form"
            | "if"
            | "ifchanged"
            | "include"
            | "increment"
            | "layout"
            | "liquid"
            | "paginate"
            | "partial"
            | "render"
            | "section"
            | "sections"
            | "tablerow"
            | "unless"
            | "when"
    )
}

/// Extract the Liquid tag name matching Ruby Liquid's `TagName = /#|\w+/` when a known
/// non-raw tag, branch keyword, or closing `end*` tag is followed immediately by ASCII
/// non-word markup (e.g. `when'a'`, `render'x'`, `endunless}`).
pub(crate) fn liquid_tag_name(s: &str) -> &str {
    let t = js_trim_start(s);
    let word = match js_find_space(t) {
        Some(i) => &t[..i],
        None => t,
    };
    if find_ascii(t, "{%").is_some() {
        return word;
    }
    let bytes = word.as_bytes();
    let mut id_len = 0;
    while id_len < bytes.len() && (bytes[id_len].is_ascii_alphanumeric() || bytes[id_len] == b'_') {
        id_len += 1;
    }
    if id_len > 0 && id_len < bytes.len() && bytes[id_len].is_ascii() {
        let prefix = &word[..id_len];
        if is_non_raw_tag_name(prefix) {
            return prefix;
        }
    }
    word
}

/// JS `toLowerCase() === lower` where `lower` is already lowercase.
pub(crate) fn js_lower_eq(s: &str, lower: &str) -> bool {
    if s.is_ascii() {
        s.eq_ignore_ascii_case(lower)
    } else {
        s.to_lowercase() == lower
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_whitespace_helpers() {
        assert_eq!(js_trim("\u{a0} \tx\u{2028}y \u{3000}\n"), "x\u{2028}y");
        assert_eq!(js_trim(" \u{feff} "), "");
        assert_eq!(js_find_space("é\u{2009}x y"), Some(2));
        assert_eq!(js_find_space("éx"), None);
    }

    #[test]
    fn fails_past_max_depth_without_overflowing() {
        let n = MAX_DEPTH;
        let ifs = |n| "{% if a %}".repeat(n) + &"{% endif %}".repeat(n);
        let markup_is_str = |source: &str| match parse(source).unwrap().children.remove(0) {
            ast::Node::LiquidTag(t) => matches!(t.markup, ast::Markup::Str(_)),
            ast::Node::LiquidVariableOutput(o) => matches!(o.markup, ast::Markup::Str(_)),
            node => panic!("{node:?}"),
        };
        // On the test thread's 2 MB stack: the parser starts threads of its own as it goes deeper.
        assert!(parse(&ifs(n)).is_ok());
        let e = parse(&ifs(n + 1)).unwrap_err();
        assert_eq!(
            (e.name, e.message.as_str()),
            ("RangeError", "Maximum call stack size exceeded")
        );
        let divs = "<div>".repeat(2 * n) + &"</div>".repeat(2 * n);
        assert_eq!(parse(&divs).unwrap_err(), e);
        // Too-deep markup is a string, like markup that doesn't parse.
        for source in [
            format!("{{{{ x{}{} }}}}", "[a".repeat(n + 1), "]".repeat(n + 1)),
            format!("{{% if a{} %}}{{% endif %}}", " or a".repeat(n + 1)),
            format!(
                "{{% liquid\n{}{}%}}",
                "if a\n".repeat(n + 1),
                "endif\n".repeat(n + 1)
            ),
        ] {
            assert!(markup_is_str(&source), "{source}");
        }
    }

    #[test]
    fn parses_stray_liquid_in_raw_tags_in_linear_time() {
        // A stray `{{` in a raw tag's body runs past its end tag, so the parser re-tokenizes from
        // there. Re-tokenizing the whole rest of the document each time took 100 to 200 times as
        // long as a plain document of the same size.
        let time = |source: &str| {
            let start = std::time::Instant::now();
            assert!(parse(source).is_ok());
            start.elapsed()
        };
        let (n, raw) = (3000, "{% raw %}{{ x{% endraw %}");
        let attr = format!("<a href=\"{raw}\">{raw}</a>");
        let tail = "}}".to_string() + &"<a>b</a>".repeat(3 * n);
        for stray in [raw.repeat(n), raw.repeat(n) + &tail, attr.repeat(n) + &tail] {
            let plain = time(&"<a>b</a>".repeat(stray.len() / 8));
            assert!(time(&stray) < 20 * plain, "{}", &stray[..60]);
        }
    }

    #[test]
    fn splits_non_raw_tag_names_like_ruby_full_token() {
        assert_eq!(liquid_tag_name("render'card'"), "render");
        assert_eq!(liquid_tag_name("when'alpha'"), "when");
        assert_eq!(liquid_tag_name("endunless}"), "endunless");
        assert_eq!(liquid_tag_name("endpartial}"), "endpartial");
        assert_eq!(liquid_tag_name("assign=x=1"), "assign");

        assert_eq!(liquid_tag_name("foo'bar'"), "foo'bar'");
        assert_eq!(liquid_tag_name("raw'x'"), "raw'x'");
        assert_eq!(liquid_tag_name("end█"), "end█");
        assert_eq!(liquid_tag_name("if█"), "if█");
        assert_eq!(liquid_tag_name("if{% foo %}"), "if{%");
    }

    #[test]
    fn parse_liquid_strict_ignores_html_but_enforces_liquid_structure() {
        let doc = parse_liquid_strict("<div>{% if a %}</div>{% endif %}").unwrap();
        assert_eq!(doc.children.len(), 2);
        assert!(matches!(doc.children[0], ast::Node::TextNode(_)));
        assert!(matches!(doc.children[1], ast::Node::LiquidTag(_)));

        let broken_assign = parse_liquid_strict("<div>{% assign = 1 %}").unwrap();
        assert_eq!(broken_assign.children.len(), 2);
        assert!(matches!(
            &broken_assign.children[1],
            ast::Node::LiquidTag(t) if t.name == "assign"
        ));

        let unclosed_if = parse_liquid_strict("<div>{% if a %}</div>").unwrap_err();
        assert!(unclosed_if.message.contains("LiquidTag 'if' was closed"));

        let unclosed_raw = parse_liquid_strict("{% raw %}hello").unwrap_err();
        assert!(unclosed_raw
            .message
            .contains("LiquidRawTag 'raw' was closed"));

        assert!(parse_liquid_strict("{{ x").is_err());
        assert!(parse_liquid_strict("{% if a").is_err());
        assert!(parse_liquid_strict("{% if a %}{% endfor %}").is_err());
        assert!(parse_liquid_strict("{% endif %}").is_err());
        assert!(parse_liquid_strict("{% capture x %}{% else %}{% endcapture %}").is_err());

        let unclosed_liquid = parse_liquid_strict("{% liquid\n  if a\n%}").unwrap();
        assert!(matches!(
            &unclosed_liquid.children[0],
            ast::Node::LiquidTag(t)
                if t.name == "liquid"
                    && t.reason.as_deref() == Some("Unclosed block tag 'if' in {% liquid %} block")
        ));
    }

    #[test]
    fn javascript_and_stylesheet_bodies_are_literal_raw_text() {
        let js_src = "{% javascript %}const a = '{% endif %}'; const b = '{{';{% endjavascript %}";
        for parse_fn in [parse, parse_liquid, parse_liquid_strict] {
            let js_doc = parse_fn(js_src).unwrap();
            let ast::Node::LiquidRawTag(js_tag) = &js_doc.children[0] else {
                panic!("expected LiquidRawTag for javascript");
            };
            assert_eq!(js_tag.name, "javascript");
            assert_eq!(
                js_tag.body.value,
                "const a = '{% endif %}'; const b = '{{';"
            );
            assert_eq!(js_tag.body.nodes.len(), 1);
            assert!(matches!(js_tag.body.nodes[0], ast::Node::TextNode(_)));
        }

        let css_src = "{% stylesheet %}/* {% endif %} {{ */{% endstylesheet %}";
        for parse_fn in [parse, parse_liquid, parse_liquid_strict] {
            let css_doc = parse_fn(css_src).unwrap();
            let ast::Node::LiquidRawTag(css_tag) = &css_doc.children[0] else {
                panic!("expected LiquidRawTag for stylesheet");
            };
            assert_eq!(css_tag.name, "stylesheet");
            assert_eq!(css_tag.body.value, "/* {% endif %} {{ */");
            assert_eq!(css_tag.body.nodes.len(), 1);
            assert!(matches!(css_tag.body.nodes[0], ast::Node::TextNode(_)));
        }

        let trailing_endif =
            parse_liquid_strict("{% javascript %}const b = '{{';{% endjavascript %}{% endif %}")
                .unwrap_err();
        assert!(trailing_endif
            .message
            .contains("Attempting to close LiquidTag 'if' before it was opened"));

        let after_comment = parse_liquid_strict(
            "{% comment %}{% javascript %}{% endcomment %}{% endif %}{% endjavascript %}",
        )
        .unwrap_err();
        assert!(after_comment
            .message
            .contains("Attempting to close LiquidTag 'if' before it was opened"));

        let style_endif = parse_liquid_strict("{% style %}{% endif %}{% endstyle %}").unwrap_err();
        assert!(style_endif
            .message
            .contains("Attempting to close LiquidTag 'if' before it was opened"));

        let unclosed_js = parse_liquid_strict("{% javascript %}const a = 1;").unwrap_err();
        assert!(unclosed_js
            .message
            .contains("Attempting to end parsing before LiquidRawTag 'javascript' was closed"));

        let unclosed_css = parse_liquid_strict("{% stylesheet %}.a {}").unwrap_err();
        assert!(unclosed_css
            .message
            .contains("Attempting to end parsing before LiquidRawTag 'stylesheet' was closed"));
    }
}
