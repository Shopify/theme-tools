---
"@shopify/theme-check-node": patch
---

Disable global custom-check discovery in bundled builds where `process.env.WEBPACK_MODE` is set instead of falling back to `os.tmpdir()`. Workspace custom-check discovery and authorization behavior are unchanged.
