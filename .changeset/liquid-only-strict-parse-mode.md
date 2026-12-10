---
"@shopify/liquid-html-parser": minor
"@shopify/theme-check-common": patch
"theme-check-rs": minor
---

Add `parse_liquid_strict` to `liquid-parser`, treat `{% javascript %}` and `{% stylesheet %}` bodies as literal raw text by default across `@shopify/liquid-html-parser` and `liquid-parser` (matching `{% schema %}` and Ruby `Liquid::Raw`), and update `StaticStylesheetAndJavascriptTags` to parse their raw bodies on demand.
