---
"@shopify/theme-check-common": minor
"theme-check-rs": minor
---

`LiquidSyntaxError` now reports `block`, `render`, and `include` tags inside `{% liquid %}` whose opening statement spans more than one line. Liquid reads each line inside `{% liquid %}` as a separate tag, so a multi-line `block`, `render`, or `include` statement fails to render.
