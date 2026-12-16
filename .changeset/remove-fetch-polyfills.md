---
"@shopify/theme-check-common": patch
"@shopify/theme-check-docs-updater": patch
---

Replace `node-fetch` and `cross-fetch` with built-in HTTP transports (`node:http`/`node:https` in Node and `globalThis.fetch` in browsers). `getFileSize` preserves `http.globalAgent`/`https.globalAgent` and `GetFileSizeOptions.agent` behavior in Node (failing closed when an agent is passed without Node built-in HTTP modules), and `@shopify/theme-check-docs-updater` preserves configured `http.globalAgent`/`https.globalAgent` proxy behavior.
