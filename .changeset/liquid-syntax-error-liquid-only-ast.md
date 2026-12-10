---
"@shopify/theme-check-common": minor
"theme-check-rs": minor
---

Run `LiquidSyntaxError` on the strict Liquid-only AST so malformed HTML does not hide Liquid syntax errors or trigger false Liquid errors, and report unclosed blocks, unclosed delimiters, mismatched end tags, and unexpected branch tags.
