---
"@shopify/liquid-html-parser": patch
"@shopify/theme-check-common": patch
"theme-check-rs": patch
---

Split known Liquid tag names at word boundaries when non-whitespace markup follows (such as `{% render'card' %}`, `{% when'alpha' %}`, and `{% endunless} %}`), and accept a leading `=` in `assign` tags in `LiquidSyntaxError` across TypeScript and Rust.
