---
"@shopify/theme-check-common": minor
"@shopify/theme-check-node": minor
"theme-check-rs": minor
---

Add raw byte reading (`readBytes` / `read_bytes`) to `AbstractFileSystem`, `NodeFileSystem`, `MockFileSystem`, and the Rust `FileSystem` traits, plus `MemoryFs::insert_bytes` and `MemoryFs::insert_size` and raw-byte/size-only file support in the check spec runner.
