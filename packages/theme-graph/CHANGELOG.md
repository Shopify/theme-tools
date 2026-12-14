# shopify/theme-graph

## 0.3.11

### Patch Changes

- Treat `.liquid` and `.json` file extensions case-insensitively across theme discovery, parsing, schema validation, theme graph resolution, and checks in TypeScript and Rust.
- Updated dependencies
  - @shopify/liquid-html-parser@2.13.0
  - @shopify/theme-check-common@4.2.0

## 0.3.10

### Patch Changes

- 0507e17e: Build the theme graph for themes with contextual templates and section groups (`*.context.<name>.json`). Their sections and blocks that inherit a `type` from the parent no longer stop the graph, which made `OrphanedSnippet` report every snippet. The blocks they add are linked, an override without `sections` is accepted, a contextual template uses its parent's layout, and contextual section groups are entry points.
- 4f5e9ff6: The `theme-graph` CLI resolves custom elements such as `<my-widget>` to the asset that defines them, so an asset used only as a custom element now appears in the graph.
- db3d76c6: Link `asset_url` references to the file Shopify serves them from, so `.css.liquid`, `.js.liquid` and `.scss.liquid` assets are no longer reported as dead code
- c4299f16: Build the theme graph when `templates/` has a file that isn't a `.json` or `.liquid` template, such as `.DS_Store` or `customers/.keep`. The graph skips it instead of failing, which made `OrphanedSnippet` report every snippet
- Updated dependencies [537c7059]
- Updated dependencies [78bbce68]
- Updated dependencies [f3d24bf8]
- Updated dependencies [78bbce68]
- Updated dependencies [28669513]
- Updated dependencies [7eea77c5]
- Updated dependencies [7d13d63f]
- Updated dependencies [5740888d]
- Updated dependencies [bb74363d]
- Updated dependencies [bbd618c8]
- Updated dependencies [4b173ff6]
- Updated dependencies [4eb8bb16]
- Updated dependencies [6d33a8bb]
- Updated dependencies [4aaa426d]
- Updated dependencies [3155a2d1]
- Updated dependencies [7bdc9e28]
- Updated dependencies [33b1f3aa]
- Updated dependencies [31551e4e]
- Updated dependencies [c374706b]
- Updated dependencies [cf24f8d3]
- Updated dependencies [9a0377db]
- Updated dependencies [911a4513]
- Updated dependencies [df89377a]
- Updated dependencies [f8e75c0b]
- Updated dependencies [9f110b3f]
- Updated dependencies [66e654a9]
- Updated dependencies [dc25d305]
- Updated dependencies [4b173ff6]
  - @shopify/theme-check-common@4.1.0
  - @shopify/liquid-html-parser@2.12.3

## 0.3.9

### Patch Changes

- Patch bump because it depends on:
  - @shopify/liquid-html-parser
  - @shopify/theme-check-common
- Updated dependencies [61cae020]
  - @shopify/liquid-html-parser@2.12.2
  - @shopify/theme-check-common@4.0.2

## 0.3.8

### Patch Changes

- Patch bump because it depends on:
  - @shopify/liquid-html-parser
  - @shopify/theme-check-common
- Updated dependencies [19c3b6ab]
- Updated dependencies [f1f29bdd]
- Updated dependencies [cbe4c7f2]
- Updated dependencies [0dcea3cd]
  - @shopify/theme-check-common@4.0.1
  - @shopify/liquid-html-parser@2.12.1

## 0.3.7

### Patch Changes

- Updated dependencies [7cb4970d]
- Updated dependencies [7cb4970d]
- Updated dependencies [7cb4970d]
- Updated dependencies [c8099ba8]
- Updated dependencies [320fa1fe]
- Updated dependencies [5b634d93]
- Updated dependencies [7cb4970d]
- Updated dependencies [a73b174f]
- Updated dependencies [7cb4970d]
- Updated dependencies [c587ae08]
- Updated dependencies [7cb4970d]
- Updated dependencies [5aec106f]
- Updated dependencies [34dae62b]
  - @shopify/liquid-html-parser@2.12.0
  - @shopify/theme-check-common@4.0.0

## 0.3.6

### Patch Changes

- 286b04fb: Accept canonical app block paths in `{% block %}` tags.

  The parser accepts `shopify://apps/<app>/blocks/<handle>/<uuid>` as a block type and keeps rejecting malformed app paths. `LiquidSyntaxError` reports arguments and content on app block paths, because app blocks render with the settings their app provides. `block.name` stays allowed.

  App block paths do not produce local theme-file document links or dependencies in the theme graph.

- 02380e2f: Build the theme graph for a theme without an `assets` folder. `getWebComponentMap` used to reject, so the language server never had a graph for that theme, even after the folder was created.
- Updated dependencies [286b04fb]
- Updated dependencies [84a458be]
- Updated dependencies [c0ae8785]
- Updated dependencies [d9c843c3]
- Updated dependencies [af297bab]
- Updated dependencies [c81fc198]
  - @shopify/liquid-html-parser@2.11.0
  - @shopify/theme-check-common@3.31.0

## 0.3.5

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [83512552]
- Updated dependencies [e0f63a00]
- Updated dependencies [4574b6ad]
  - @shopify/theme-check-common@3.30.1

## 0.3.4

### Patch Changes

- Patch bump because it depends on:
  - @shopify/liquid-html-parser
  - @shopify/theme-check-common
- Updated dependencies [699780b7]
- Updated dependencies [0bbd0f8b]
- Updated dependencies [86058651]
- Updated dependencies [169ff04d]
- Updated dependencies [2a150cd2]
- Updated dependencies [9c04ccbc]
- Updated dependencies [9f1fa97b]
  - @shopify/theme-check-common@3.30.0
  - @shopify/liquid-html-parser@2.10.2

## 0.3.3

### Patch Changes

- 8bc5e038: Fix orphaned-snippet detection by following layout and `{% block %}` references.
- Updated dependencies [74185263]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
  - @shopify/liquid-html-parser@2.10.1
  - @shopify/theme-check-common@3.29.1

## 0.3.2

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [54c5cc81]
- Updated dependencies [f2071b6d]
- Updated dependencies [9c46aac0]
  - @shopify/theme-check-common@3.29.0

## 0.3.1

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [d4ec896e]
  - @shopify/theme-check-common@3.28.1

## 0.3.0

### Minor Changes

- 6803e99c: Adopt the hand-written `liquid-html-parser` for performance

  Replace the parser-combinator-based Liquid/HTML parser with a hand-written
  recursive-descent parser. The new parser is significantly faster, adds
  resilient parsing (it recovers from malformed input instead of bailing), and is
  adapted to the theme-tools source model. `theme-language-server-common`,
  `theme-check-common`, `prettier-plugin-liquid`, and `theme-graph` are updated to
  consume the new parser.

### Patch Changes

- Updated dependencies [6803e99c]
- Updated dependencies [6803e99c]
  - @shopify/liquid-html-parser@2.10.0
  - @shopify/theme-check-common@3.28.0

## 0.2.8

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [180eacbe]
  - @shopify/theme-check-common@3.27.0

## 0.2.7

### Patch Changes

- 8e63afac: Treat theme app extension blocks as theme graph entry points so snippets rendered by app blocks are not reported as orphaned.
- cacd8f32: [internal] local development fix for breakpoints
- Updated dependencies [388cd60b]
- Updated dependencies [3cc63ff2]
- Updated dependencies [cacd8f32]
  - @shopify/theme-check-common@3.26.1

## 0.2.6

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [892683dc]
- Updated dependencies [e330f115]
  - @shopify/theme-check-common@3.26.0

## 0.2.5

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [5f098a2d]
  - @shopify/theme-check-common@3.25.1

## 0.2.4

### Patch Changes

- 78a55fc0: [internal] Moving @shopify/theme-check-node to being a dev-dependency of the package
- Updated dependencies [e10da7cc]
- Updated dependencies [020d34fd]
- Updated dependencies [69513792]
- Updated dependencies [78a55fc0]
  - @shopify/theme-check-common@3.25.0

## 0.2.3

### Patch Changes

- Patch bump because it depends on:
  - @shopify/liquid-html-parser
  - @shopify/theme-check-common
  - @shopify/theme-check-node
- Updated dependencies [346cc150]
- Updated dependencies [2df8b65e]
- Updated dependencies [bc8002ba]
- Updated dependencies [b1bca3f9]
  - @shopify/theme-check-common@3.24.0
  - @shopify/theme-check-node@3.24.0
  - @shopify/liquid-html-parser@2.9.2

## 0.2.2

### Patch Changes

- a7444f17: Include @shopify/theme-check-node as a dependency
- 8f523617: Bump to TypeScript 5
- Updated dependencies [8f523617]
  - @shopify/theme-check-common@3.23.1
  - @shopify/theme-check-node@3.23.1
  - @shopify/liquid-html-parser@2.9.1

## 0.2.1

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [f00a1620]
- Updated dependencies [450b3f28]
- Updated dependencies [4bcb1126]
- Updated dependencies [dd1f4c8f]
  - @shopify/theme-check-common@3.23.0

## 0.2.0

### Minor Changes

- 0380e438: Added a new OrphanedSnippet theme check to discover and warn if a snippet isn't referenced anywhere

### Patch Changes

- Updated dependencies [2fb378ca]
- Updated dependencies [0c0f6c06]
- Updated dependencies [c2228360]
- Updated dependencies [0380e438]
- Updated dependencies [2784a83b]
- Updated dependencies [39a6e632]
  - @shopify/theme-check-common@3.22.0

## 0.1.5

### Patch Changes

- Patch bump because it depends on:
  - @shopify/liquid-html-parser
  - @shopify/theme-check-common
- Updated dependencies [6a1512db]
- Updated dependencies [a7d0e2d0]
- Updated dependencies [e1bf12c7]
- Updated dependencies [1ebf9246]
- Updated dependencies [374ff3de]
- Updated dependencies [b226e52c]
- Updated dependencies [0bfc7859]
  - @shopify/liquid-html-parser@2.9.0
  - @shopify/theme-check-common@3.21.0

## 0.1.4

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [d605777f]
  - @shopify/theme-check-common@3.20.1

## 0.1.3

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [f28daa84]
- Updated dependencies [4ae72589]
- Updated dependencies [23992051]
- Updated dependencies [8ab6a8e7]
  - @shopify/theme-check-common@3.20.0

## 0.1.2

### Patch Changes

- ce7c01e5: Allow SVGs and images to appear on theme-graph dependencies
- Updated dependencies [a3a513dc]
  - @shopify/theme-check-common@3.19.0

## 0.1.1

### Patch Changes

- Patch bump because it depends on @shopify/theme-check-common
- Updated dependencies [ce5cb33a]
  - @shopify/theme-check-common@3.18.1

## 0.1.0

### Minor Changes

- 4477a6d9: Introduce `@shopify/theme-graph`, a data structure that represents all the modules in a Shopify theme

### Patch Changes

- Updated dependencies [649da6df]
- Updated dependencies [4477a6d9]
- Updated dependencies [606053f1]
- Updated dependencies [444c9edc]
  - @shopify/theme-check-common@3.18.0
