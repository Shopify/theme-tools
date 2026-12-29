---
"theme-check-rs": minor
---

Add `Checker::cache`, which keeps the parse and the JSON validation of each file between runs, up to a number of bytes of their text. A run reuses the work of each file whose path and text did not change, so a theme is checked again faster after a few of its files change.
