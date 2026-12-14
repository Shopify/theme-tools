# @shopify/theme-language-server-common

## 3.1.1

### Patch Changes

- Treat `.liquid` and `.json` file extensions case-insensitively across theme discovery, parsing, schema validation, theme graph resolution, and checks in TypeScript and Rust.
- Updated dependencies
  - @shopify/liquid-html-parser@2.13.0
  - @shopify/theme-check-common@4.2.0
  - @shopify/theme-graph@0.3.11

## 3.1.0

### Minor Changes

- 537c7059: Add support for `article_list` theme settings and infer their values as arrays of articles.

### Patch Changes

- db3d76c6: Open the file Shopify serves an `asset_url` from, such as `assets/theme.css.liquid` for `'theme.css'`, when following its document link
- af2e1a78: Stop inserting a second closing tag when you type `>` on an element that is already closed, while an ancestor is unclosed and later syntax doesn't parse, as in `<div><p>|</p>{{ unfinished`.
- 31ed480c: Queue debounced theme checks so triggers are not dropped and asynchronous runs do not overlap.
- 06f53e08: Invalidate ancestor directory caches after watched file changes and renames.
- cf24f8d3: The language server takes a `remoteFileSize` dependency for AssetSizeCSS and AssetSizeJavaScript. theme-language-server-node passes theme-check-node's, which is now exported, so in the editor a host name that resolves to an address that is not public gets no request either.
- 33b1f3aa: Close the newly opened HTML element when typing `>` before an existing parent closing tag, and close `<script>` and `<style>` again. Typing `>` on an element that already has its closing tag inserts nothing, as long as the rest of the document parses.
- a84a247b: Surface orphaned (dead) files on startup with a notification

  Turn on the new `themeCheck.checkOrphanedFilesOnBoot` setting (default `false`) to have the VS Code extension check each theme for orphaned files on startup, instead of running the dead-code command manually. Each theme with orphaned files gets a dismissable notification that names the theme, with **Review** (opens the dead-code picker) and **Don't show again** actions. The check is off when `themeCheck.preloadOnBoot` is false.

  Dead code now lists only theme files the theme graph can link to. It no longer reports tooling files such as `assets/package.json` and `assets/jsconfig.json`, or Liquid assets the graph doesn't follow, such as `assets/icon.svg.liquid`.

- 70b74b76: Renaming a section or block to a file name with a character that JSON escapes, such as `"`, now writes the escaped name in templates, section groups, `config/settings_data.json` and `{% schema %}` tags, so these files stay valid JSON.
- 70b74b76: A theme no longer includes the files of a sibling theme whose directory name starts with the same text, such as `themes/shop-preview` for `themes/shop`. Renaming a section, block, snippet or asset in one theme no longer edits the other one.
- 935d6f75: Refresh only the folders that a file rename, create or delete changes, instead of every folder up to the file system root
- 5f9228af: Update section types in `config/settings_data.json` when a section file is renamed.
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
- Updated dependencies [0507e17e]
- Updated dependencies [cf24f8d3]
- Updated dependencies [9a0377db]
- Updated dependencies [911a4513]
- Updated dependencies [df89377a]
- Updated dependencies [f8e75c0b]
- Updated dependencies [4f5e9ff6]
- Updated dependencies [db3d76c6]
- Updated dependencies [c4299f16]
- Updated dependencies [9f110b3f]
- Updated dependencies [66e654a9]
- Updated dependencies [dc25d305]
- Updated dependencies [4b173ff6]
  - @shopify/theme-check-common@4.1.0
  - @shopify/liquid-html-parser@2.12.3
  - @shopify/theme-graph@0.3.10

## 3.0.2

### Patch Changes

- Updated dependencies
- Updated dependencies [61cae020]
  - @shopify/theme-graph@0.3.9
  - @shopify/liquid-html-parser@2.12.2
  - @shopify/theme-check-common@4.0.2

## 3.0.1

### Patch Changes

- fe8a2f1f: Stop creating local file links for section and block `type` values starting with `shopify://` in JSON files and Liquid schema tags.
- Updated dependencies
- Updated dependencies [19c3b6ab]
- Updated dependencies [f1f29bdd]
- Updated dependencies [cbe4c7f2]
- Updated dependencies [0dcea3cd]
  - @shopify/theme-graph@0.3.8
  - @shopify/theme-check-common@4.0.1
  - @shopify/liquid-html-parser@2.12.1

## 3.0.0

### Minor Changes

- 803a88a5: Require consent for third-party Theme Checks and expose structured skipped-check diagnostics to callers.

### Patch Changes

- 7cb4970d: Type `{% block %}` and `{% section %}` arguments as one `BlockArgument`, whose value is a scalar or a single-level array literal, instead of a `LiquidNamedArgument | BlockArrayArgument` union. Completions narrow on the argument's value.
- 7cb4970d: Parse the Liquid inside HTML comments. Liquid renders it, and its tags can open, branch and close blocks, so `{% if a %}<!-- {% endif %} -->` no longer fails with an unclosed `if`.
  - `HtmlComment` has `children` (text and Liquid) and `blockStartPosition`/`blockEndPosition` for its delimiters.
  - A comment that crosses a Liquid block boundary is split there, and each part has an empty delimiter range on the split side.
  - A comment that never closes ends at the end of the file, as in a browser.
  - An end tag in a comment that closes no block is a parse error, as in Liquid.
  - The `opaqueHtmlComments` option keeps comment bodies opaque.

  **Behavior changes**
  - Code that walks `children` now visits the Liquid and text inside HTML comments.
  - `<!-- {% if a %} --><p>x</p><!-- {% endif %} -->` is one comment whose `if` holds `<p>x</p>` as text, not two comments around a `<p>` element.
  - `<!-- {% endif %} -->` with no open `if` no longer parses. An unclosed `<!--` and `{% if a %}<!-- {% endif %} -->` now parse.
  - Code that creates `HtmlComment` nodes must set `children`, `blockStartPosition` and `blockEndPosition`.

  Pass `opaqueHtmlComments: true` to get the previous tree for these templates.

  Checks now see the Liquid in HTML comments, and completions work inside them. Prettier prints an unclosed comment as written, and can move whitespace and line breaks inside a comment that holds a Liquid block or is split by one.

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
  - @shopify/theme-graph@0.3.7

## 2.23.2

### Patch Changes

- 286b04fb: Accept canonical app block paths in `{% block %}` tags.

  The parser accepts `shopify://apps/<app>/blocks/<handle>/<uuid>` as a block type and keeps rejecting malformed app paths. `LiquidSyntaxError` reports arguments and content on app block paths, because app blocks render with the settings their app provides. `block.name` stays allowed.

  App block paths do not produce local theme-file document links or dependencies in the theme graph.

- b9a862fb: Rebuild a theme graph that failed to build when a file changes. Before, the failed graph stayed until the language server restarted.
- Updated dependencies [286b04fb]
- Updated dependencies [84a458be]
- Updated dependencies [c0ae8785]
- Updated dependencies [d9c843c3]
- Updated dependencies [af297bab]
- Updated dependencies [c81fc198]
- Updated dependencies [02380e2f]
  - @shopify/liquid-html-parser@2.11.0
  - @shopify/theme-check-common@3.31.0
  - @shopify/theme-graph@0.3.6

## 2.23.1

### Patch Changes

- Updated dependencies [83512552]
- Updated dependencies
- Updated dependencies [e0f63a00]
- Updated dependencies [4574b6ad]
  - @shopify/theme-check-common@3.30.1
  - @shopify/theme-graph@0.3.5

## 2.23.0

### Minor Changes

- 96af869d: Support LiquidDoc string enums in hovers and completions

  Allowed values are kept through assignments, and `render`, `content_for` and `block` parameter completions insert the first one. The `default` filter widens enum values to `string`.

### Patch Changes

- 0bbd0f8b: Complete and hover the implicit `content` parameter inside `blocks/*.liquid`.

  Bare `content` is a `string` variable in every theme block file, and `block.content` is a `string` property there. A later assign or capture changes the variable's type from that point. A schema setting or LiquidDoc parameter named `content` keeps the `string` type.

- 1dd77e8e: Complete and hover `block` tag arguments from the target block's schema settings, LiquidDoc parameters, and built-in `content`.

  Completion offers plain parameter names with schema-derived value templates and skips arguments the call already passes. Completion and hover show requiredness, the Liquid type, the LiquidDoc description, and the theme setting's label and info, resolving `t:` keys from the default schema locale. The `block` tag is offered only in `templates/**/*.liquid` and `layout/*.liquid` files.

  Inside `blocks/*.liquid`, each schema setting ID also completes and hovers as a plain variable with the same schema-derived type as `block.settings.<id>`. A same-named LiquidDoc parameter describes that variable, and the schema sets its type.

- Updated dependencies
- Updated dependencies [699780b7]
- Updated dependencies [0bbd0f8b]
- Updated dependencies [86058651]
- Updated dependencies [169ff04d]
- Updated dependencies [2a150cd2]
- Updated dependencies [9c04ccbc]
- Updated dependencies [9f1fa97b]
  - @shopify/theme-graph@0.3.4
  - @shopify/theme-check-common@3.30.0
  - @shopify/liquid-html-parser@2.10.2

## 2.22.3

### Patch Changes

- 4091c063: Add a document link for the `{% block 'name' %}` tag so cmd+click on the block
  name navigates to `blocks/<name>.liquid`.
- Updated dependencies [74185263]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
- Updated dependencies [8bc5e038]
  - @shopify/liquid-html-parser@2.10.1
  - @shopify/theme-check-common@3.29.1
  - @shopify/theme-graph@0.3.3

## 2.22.2

### Patch Changes

- Updated dependencies
- Updated dependencies [54c5cc81]
- Updated dependencies [f2071b6d]
- Updated dependencies [9c46aac0]
  - @shopify/theme-graph@0.3.2
  - @shopify/theme-check-common@3.29.0

## 2.22.1

### Patch Changes

- Updated dependencies
- Updated dependencies [d4ec896e]
  - @shopify/theme-graph@0.3.1
  - @shopify/theme-check-common@3.28.1

## 2.22.0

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
  - @shopify/theme-graph@0.3.0

## 2.21.4

### Patch Changes

- Updated dependencies
- Updated dependencies [180eacbe]
  - @shopify/theme-graph@0.2.8
  - @shopify/theme-check-common@3.27.0

## 2.21.3

### Patch Changes

- e7226d80: Fix tag/filter doc warnings collapsing onto the previous line on hover. Blockquote admonitions (e.g. the `image_url` filter's Caution/Note) are now preserved on their own lines instead of being flattened into the surrounding text.
- 8e63afac: Treat theme app extension blocks as theme graph entry points so snippets rendered by app blocks are not reported as orphaned.
- cacd8f32: [internal] local development fix for breakpoints
- Updated dependencies [388cd60b]
- Updated dependencies [3cc63ff2]
- Updated dependencies [8e63afac]
- Updated dependencies [cacd8f32]
  - @shopify/theme-check-common@3.26.1
  - @shopify/theme-graph@0.2.7

## 2.21.2

### Patch Changes

- 892683dc: Restore `ValidScopedCSSClass` to the recommended config after fixing its save-latency regression on large themes. The check's per-file CSS class extraction now lives on the language server's document model, so it is memoized per file version and invalidated automatically when a file changes — no more full-theme rescan on every save. Also skips syntax-tree parsing for Liquid files that have no stylesheet tag. Resolves [#1179](https://github.com/Shopify/theme-tools/issues/1179) and reverses the temporary opt-out from [#1180](https://github.com/Shopify/theme-tools/pull/1180).
- Updated dependencies
- Updated dependencies [892683dc]
- Updated dependencies [e330f115]
  - @shopify/theme-graph@0.2.6
  - @shopify/theme-check-common@3.26.0

## 2.21.1

### Patch Changes

- Updated dependencies
- Updated dependencies [5f098a2d]
  - @shopify/theme-graph@0.2.5
  - @shopify/theme-check-common@3.25.1

## 2.21.0

### Minor Changes

- 78a55fc0: Introduce new theme-check to detect invalid CSS class usage in HTML

  `ValidScopedCSSClass` detects invalid CSS classes in HTML if it deems them being out of scope.
  A CSS class is in-scope if it matches any of the following:
  - The CSS class is declared in `assets/*.css` file
  - The CSS class is declared in the file's `stylesheet` tag
  - The CSS class is declared in a _direct_ ancestor's `stylesheet` tag
  - The CSS class is declared in a snippet file's `stylesheet` tag that is rendered by this file or its direct ancestor (recursive)

### Patch Changes

- b049a84c: Read only liquid and JSON files from theme directories (assets, blocks, config, layout, locales, sections, snippets, templates) when preloading files
- f15566c5: add tabstops to translations variables
- 020d34fd: Add support for color_palette input type
- 69513792: Allow theme app extensions to use block-level completion items in snippets
- Updated dependencies [e10da7cc]
- Updated dependencies [020d34fd]
- Updated dependencies [78a55fc0]
- Updated dependencies [69513792]
- Updated dependencies [78a55fc0]
  - @shopify/theme-check-common@3.25.0
  - @shopify/theme-graph@0.2.4

## 2.20.2

### Patch Changes

- bf2d6b02: Fix rename not triggering when cursor is at the first character of a LiquidDoc param name
- b1bca3f9: Upgrade prettier to v3 (internal)
- Updated dependencies
- Updated dependencies [346cc150]
- Updated dependencies [2df8b65e]
- Updated dependencies [bc8002ba]
- Updated dependencies [b1bca3f9]
  - @shopify/theme-graph@0.2.3
  - @shopify/theme-check-common@3.24.0
  - @shopify/liquid-html-parser@2.9.2

## 2.20.1

### Patch Changes

- 8f523617: Bump to TypeScript 5
- 4fca8ef6: Added jj to the URI prefixes ignored by hasUnsupportedDocument
- Updated dependencies [a7444f17]
- Updated dependencies [8f523617]
  - @shopify/theme-graph@0.2.2
  - @shopify/theme-check-common@3.23.1
  - @shopify/liquid-html-parser@2.9.1

## 2.20.0

### Minor Changes

- 450b3f28: Add schema translation go-to-definition support
- dae70e0a: Added document linking inside schema tags, which enhances developer experience
- 4bcb1126: Add translation key go-to-definition support
- 089d8c0c: Added document linking inside json files

### Patch Changes

- Updated dependencies
- Updated dependencies [f00a1620]
- Updated dependencies [450b3f28]
- Updated dependencies [4bcb1126]
- Updated dependencies [dd1f4c8f]
  - @shopify/theme-graph@0.2.1
  - @shopify/theme-check-common@3.23.0

## 2.19.0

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
  - @shopify/theme-graph@0.2.0

## 2.18.0

### Minor Changes

- 1ebf9246: Detect and fix use of boolean expressions

### Patch Changes

- Updated dependencies
- Updated dependencies [6a1512db]
- Updated dependencies [a7d0e2d0]
- Updated dependencies [e1bf12c7]
- Updated dependencies [1ebf9246]
- Updated dependencies [374ff3de]
- Updated dependencies [b226e52c]
- Updated dependencies [0bfc7859]
  - @shopify/theme-graph@0.1.5
  - @shopify/liquid-html-parser@2.9.0
  - @shopify/theme-check-common@3.21.0

## 2.17.5

### Patch Changes

- Updated dependencies
- Updated dependencies [d605777f]
  - @shopify/theme-graph@0.1.4
  - @shopify/theme-check-common@3.20.1

## 2.17.4

### Patch Changes

- Updated dependencies [f28daa84]
- Updated dependencies
- Updated dependencies [4ae72589]
- Updated dependencies [23992051]
- Updated dependencies [8ab6a8e7]
  - @shopify/theme-check-common@3.20.0
  - @shopify/theme-graph@0.1.3

## 2.17.3

### Patch Changes

- Updated dependencies [ce7c01e5]
- Updated dependencies [a3a513dc]
  - @shopify/theme-graph@0.1.2
  - @shopify/theme-check-common@3.19.0

## 2.17.2

### Patch Changes

- ce5cb33a: Gracefully handle files that are not part of a theme
- Updated dependencies
- Updated dependencies [ce5cb33a]
  - @shopify/theme-graph@0.1.1
  - @shopify/theme-check-common@3.18.1

## 2.17.1

### Patch Changes

- 8781b269: Fix race condition from JSONLanguageService setup

## 2.17.0

### Minor Changes

- 4477a6d9: Add dependencies, references and dead code identification support

### Patch Changes

- Updated dependencies [649da6df]
- Updated dependencies [4477a6d9]
- Updated dependencies [606053f1]
- Updated dependencies [4477a6d9]
- Updated dependencies [444c9edc]
  - @shopify/theme-check-common@3.18.0
  - @shopify/theme-graph@0.1.0

## 2.16.0

### Minor Changes

- ae37297b: Update LiquidDocTagCompletionProvider to support completions for free-form text nodes
- b1f92c63: Display filter parameter documentation on hover

### Patch Changes

- c183dfd3: Add completion + hover support for presets/default section block settings
  - Preset + Default block settings will pick up Section block for completion + hover support
    - If the setting label is a translation, it will be translated during hover

  E.g.

  ```
  {
    "name": "Example Section",
    "blocks": [
      {
        "type": "local_block",
        "name": "My local block",
        "settings": [
          {
            "type": "text",
            "id": "local_block_text",
            "label": "Local Block Text",
            "default": "This is a block"
          }
        ]
      }
    ],
    "presets": [
      {
        "name": "Preset Example Section",
        "category": "Custom",
        "blocks": [
          {
            "type": "local_block",
            "name": "Preset Block Text",
            "settings": {
              // Code completion will show `local_block_text` with "Local Block Text" during hover
              "█": ""
            }
          }
        ]
      }
    ]
  }
  ```

- Updated dependencies [4d9ba806]
  - @shopify/theme-check-common@3.17.1

## 2.15.2

### Patch Changes

- Updated dependencies [20625a1b]
- Updated dependencies [c3504252]
  - @shopify/theme-check-common@3.17.0

## 2.15.1

### Patch Changes

- Updated dependencies [83b1b760]
  - @shopify/theme-check-common@3.16.1

## 2.15.0

### Minor Changes

- a1fa7376: Support LiquidDoc param array types
  - LiquidDoc param types supports 1D arrays as param types
  - Square brackets are placed after the param type to denote arrays

  E.g.

  ```
  {% doc %}
    @param {product[]} my_products - an array of products
    @param {string[]} my_strings - an array of strings
  {% enddoc %}
  ```

- 19f5589b: Add `content_for` argument hover support
  - Hovering over `type` argument inside `{% content_for 'block' %}` tag shows LiquidDoc inside that block
  - Hovering over arguments inside `{% content_for 'block' %}` shows their respective LiquidDoc parameter description

### Patch Changes

- 4d2a2bac: Add hover support of builtin array and string properties
- 37d7b2f3: [BugFix] Update `doc` tag code completion template
- 1142ffea: Make the return type of the default filter be the one of its argument
- 90577cd2: Fix hover when cursor is directly after a `.`
- ea6440ab: Variable hover should always show something even if its type is unknown
- Updated dependencies [37f41c6e]
- Updated dependencies [7f243690]
- Updated dependencies [a1fa7376]
- Updated dependencies [90577cd2]
- Updated dependencies [19f5589b]
  - @shopify/theme-check-common@3.16.0

## 2.14.1

### Patch Changes

- Updated dependencies [d7949240]
  - @shopify/theme-check-common@3.15.1

## 2.14.0

### Minor Changes

- a126ab54: Support `content_for` param completion using LiquidDoc

### Patch Changes

- 067a75eb: Improve parsing logic around aliases
- aa43656b: [internal] Building blocks to support LiquidDoc for blocks
- Updated dependencies [4d557619]
- Updated dependencies [067a75eb]
- Updated dependencies [aa43656b]
- Updated dependencies [dccca5a5]
- Updated dependencies [c0f42c37]
- Updated dependencies [39339f88]
- Updated dependencies [660bd7df]
- Updated dependencies [c0f42c37]
  - @shopify/theme-check-common@3.15.0
  - @shopify/liquid-html-parser@2.8.2

## 2.13.2

### Patch Changes

- d1171049: Fix LiquidDoc @param completion placeholder regression

## 2.13.1

### Patch Changes

- Updated dependencies [906455b0]
  - @shopify/theme-check-common@3.14.1

## 2.13.0

### Minor Changes

- e75f896d: [Feature] Support more types for LiquidDoc param
  - Support [liquid objects](https://shopify.dev/docs/api/liquid/objects) as LiquidDoc param type
    - Object is NOT supported if it is exclusively a global liquid variable
    - Object is NOT supported if it is deprecated

### Patch Changes

- Updated dependencies [b6f94d16]
- Updated dependencies [75c02293]
- Updated dependencies [e75f896d]
- Updated dependencies [034a803b]
  - @shopify/theme-check-common@3.14.0

## 2.12.1

### Patch Changes

- 7ff54f02: Remove dead code
- Updated dependencies [7ff54f02]
  - @shopify/liquid-html-parser@2.8.1
  - @shopify/theme-check-common@3.13.1

## 2.12.0

### Minor Changes

- 52b3d2c9: Enable tag and param type completions for LiquidDoc in theme blocks
- 886ee4b1: Update theme blocks to support static arguments only in static blocks without the `context` namespace

### Patch Changes

- 1a95a190: Introduce parsing support for a `@prompt` annotation within `{% doc %}` tags
- 44233c4f: Complete variable name before type in LiquidDoc @param completion
- Updated dependencies [1a95a190]
- Updated dependencies [d9204c55]
- Updated dependencies [886ee4b1]
- Updated dependencies [cf51a514]
- Updated dependencies [3fff76bf]
  - @shopify/liquid-html-parser@2.8.0
  - @shopify/theme-check-common@3.13.0

## 2.11.0

### Minor Changes

- 86f2c25e: Add support for the CSS Language Server when we are within `{% stylesheet %}` tags. This add support for hover-information, auto-complete and diagnostics.
- ea9f2451: Reintroduce support for `context` parameters in the `content_for` tag
- 6268e838: Allow `recommendations` as a global variable in `blocks/`

### Patch Changes

- d42ed610: Improve rendering of multi-line descriptions
- d9b58157: Make theme preload fs.readFile error resilient
- Updated dependencies [d42ed610]
- Updated dependencies [ea9f2451]
- Updated dependencies [6268e838]
  - @shopify/theme-check-common@3.12.0

## 2.10.1

### Patch Changes

- 9ffbe27d: Remove `brand` from list of metafield owner types being fetched
  - Brand is removed from ownerType
  - https://shopify.dev/docs/api/admin-graphql/latest/queries/metafieldDefinitions

- Updated dependencies [9ffbe27d]
  - @shopify/theme-check-common@3.11.1

## 2.10.0

### Minor Changes

- 1dc03172: Display completion suggestions while typing for liquiddoc annotations
- d9fc9d03: Support LiquidDoc param code completion within snippet
  - When a param is defined in LiquidDoc, it will appear as code completion suggestion
    when performing a variable lookup in the file

- 17cf30de: Renaming liquid doc params refactors render tag alias param
- 22dd956a: Renaming liquid doc params refactors render tag params

### Patch Changes

- 110bb005: Renaming variables inside snippets also renames the LiquidDoc parameters
  - You can rename doc params or variable usage in the file

- 3a68fe5f: Update hover behaviour for the {% render %} tag to render new lines for multi-line descriptions
- dafba833: [Internal] Update `getSnippetDefinitions` and `RenderSnippetHoverProvider` to account for trimmed newline characters in description and example nodes content.
- cb2b2f45: Fix bug where help text appears when hovering over liquid doc nodes outside param names
- 85579bcb: Fix spacing after @example tag in liquid doc
- Updated dependencies [8a0393a1]
- Updated dependencies [0d96194e]
- Updated dependencies [21354237]
- Updated dependencies [dafba833]
- Updated dependencies [c55077e7]
- Updated dependencies [48d4d79e]
- Updated dependencies [de877551]
- Updated dependencies [a851f379]
  - @shopify/theme-check-common@3.11.0
  - @shopify/liquid-html-parser@2.7.0

## 2.9.1

### Patch Changes

- 754f7f66: Do not allow liquid doc completion outside snippet files
- 8be77897: Add hover support for the `@description` tag
- Updated dependencies [10493c9d]
- Updated dependencies [10493c9d]
- Updated dependencies [79c9f773]
- Updated dependencies [f130a78f]
- Updated dependencies [1a4482eb]
- Updated dependencies [5ad43a8c]
- Updated dependencies [79c9f773]
- Updated dependencies [754f7f66]
- Updated dependencies [dc8c9fda]
- Updated dependencies [beccb69e]
- Updated dependencies [9563715a]
  - @shopify/liquid-html-parser@2.6.0
  - @shopify/theme-check-common@3.10.0

## 2.9.0

### Minor Changes

- f077a9ec: Adding liquid doc param type completion
  - render param completion supports default values based on param type

### Patch Changes

- Updated dependencies [f077a9ec]
- Updated dependencies [0bb780de]
  - @shopify/theme-check-common@3.9.0

## 2.8.0

### Minor Changes

- 2e4613b8: Add hover support for @example in liquid doc tags
  EX:

  ```liquid
  {% doc %}
    @example
    {{ product }}
  {% enddoc %}
  ```

- d9dbc265: - Support parsing incomplete content_for tags in completion context
  - Support content_for param completion
- e9c1d98a: Move `getSnippetDefinition` to theme-check-common
- 2db3047f: Support `render` param completion based on liquid docs
  - If you defined liquid doc parameters on a snippet, they will appear as completion options
    for parameters when rendered by a `render` tag.

- 261c2958: Support liquid doc inner tags completion + hover
  - `@param`, `@description`, `@example` will support code completion
    whenever being typed inside of `doc` tag
  - `@param`, `@description`, `@example` can be hovered to show their
    help doc

- 5eaf2950: Add hover support for named parameters in {% render %} snippet tags. Parameters that have a corresponding liquidDoc @param will render information when hovered.

### Patch Changes

- e3e1dfdf: Update document manager on git operations
- Updated dependencies [fe84a17a]
- Updated dependencies [055cef77]
- Updated dependencies [c4bbf3b5]
- Updated dependencies [d9dbc265]
- Updated dependencies [e9c1d98a]
- Updated dependencies [2db3047f]
- Updated dependencies [261c2958]
- Updated dependencies [d32afb7f]
  - @shopify/theme-check-common@3.8.0
  - @shopify/liquid-html-parser@2.5.0

## 2.7.0

### Minor Changes

- 2ef93d17: Support completion + hover for presets blocks settings under `{% schema %}` tag
  - Hover + Completion description for `presets.[].blocks.[].settings` and `default.blocks.[].settings`
    will be from the referenced block's setting's label - i.e. `settings.[].label`
    - The label will be translated if it contains a translation key

- 5312283e: Render `[]` around name of optional liquidDoc parameters when hovering over `{% render snip█pet %}` tag

### Patch Changes

- 77c2536f: Gracefully handle fs.readDirectory errors in getThemeBlockNames
- Updated dependencies [2ef93d17]
- Updated dependencies [e57979e0]
- Updated dependencies [8c9f5bcf]
  - @shopify/theme-check-common@3.7.2
  - @shopify/liquid-html-parser@2.4.0

## 2.6.1

### Patch Changes

- 841ca6d1: Update repository URL for all packages to be case sensitive
- Updated dependencies [841ca6d1]
  - @shopify/liquid-html-parser@2.3.2
  - @shopify/theme-check-common@3.7.1

## 2.6.0

### Minor Changes

- c85a6131: Cache liquidDoc fetch results
- 931dc9b9: Add hover support for Liquid snippets using {% doc %} annotations
- 9765bece: Support `default.settings` completion + hover
  - Fix bug where `presets.[].settings` hover only worked on first setting
  - Fix bug where preset block completion creates an error when `blocks` isn't defined

### Patch Changes

- 02b8967f: Prevent rendering hover tooltip for snippets that do not renderable content
- dd0cd4d2: [Internal] Modify paramDescription to be null when empty
- Updated dependencies [c85a6131]
- Updated dependencies [913d5386]
- Updated dependencies [931dc9b9]
- Updated dependencies [dd0cd4d2]
  - @shopify/theme-check-common@3.7.0
  - @shopify/liquid-html-parser@2.3.1

## 2.5.0

### Minor Changes

- ccc0c952: Support `content_for` block type completion + document link
  - The following code will offer completion suggestions based on public blocks
    within the blocks folder.

  ```
  {% content_for "block", type: "█", id: "" %}
  ```

  - You can navigate to a block file by clicking through the `type` parameter value
    within the `content_for "block"` tag.

- ac55577a: Add prettier support for LiquidDoc {% doc %} tag and @param annotation

### Patch Changes

- Updated dependencies [ac55577a]
  - @shopify/liquid-html-parser@2.3.0
  - @shopify/theme-check-common@3.6.1

## 2.4.0

### Minor Changes

- dc9c6da6: In `{% schema %}` tags, add block type completion in presets
- c60e61ba: In `{% schema %}` tags, add hover and code completion of presets settings ids
- 4a429e15: Fetch metafield definitions on start-up using CLI
- c74850c8: Add "On section rename" handling

  When `sections/*.liquid` files are renamed, we will update all references to these files in their previous locations. This includes:
  - `templates/*.json` files that referenced the old file name
  - `sections/*.json` files that referenced the old file name
  - Static section calls formatted as `{% section 'old-name' %}`

- b31e0f85: Add "On theme block rename" handling

  Whenever a theme block gets renamed, the following will now happen:
  1. References in files with a `{% schema %}` will be updated automatically
  2. References in template files will be updated automatically
  3. References in section groups will be updated automatically
  4. References in `{% content_for "block", type: "oldName" %}` will be updated automatically

### Patch Changes

- 68e1b44b: [internal] Check workspace folder client capabilities before fetching metafields
- 68e1b44b: [Bug fix] Support auto-completion on every preset setting
- Updated dependencies [c74850c8]
- Updated dependencies [c60e61ba]
- Updated dependencies [b31e0f85]
- Updated dependencies [34c2268a]
  - @shopify/theme-check-common@3.6.0

## 2.3.3

### Patch Changes

- Updated dependencies [8e909870]
- Updated dependencies [d7436b4a]
- Updated dependencies [6f1862c8]
- Updated dependencies [d01e657b]
  - @shopify/theme-check-common@3.5.0

## 2.3.2

### Patch Changes

- 2bd19d66: Fixed bug where filter completions wouldn't work on Liquid assignments

## 2.3.1

### Patch Changes

- Updated dependencies [8912fab8]
- Updated dependencies [51ec6a7a]
  - @shopify/liquid-html-parser@2.2.0
  - @shopify/theme-check-common@3.4.0

## 2.3.0

### Minor Changes

- 528127bd: Add theme block type completion in `{% schema %}`
- b2bad1f4: Add text edit completion of `{% content_for "block" %}`
- d1658353: Add filter completion support

  We'll now provide completions for Liquid filter parameters when requested.

### Patch Changes

- 4b2dec31: Fix a bug where filter completions wouldn't replace existing text
- b2bad1f4: [Internal] Add `expect.applyTextEdit(source, expected)` custom matcher
- 2228b3d9: Add required parameters when autocompleting filters

  When autocompleting a Liquid filter that has required parameters we'll
  automatically add them with tab support. For example, if you using the
  completion feature to add the `image_url` filter we'll automatically add the
  `width` and `height` parameters for it.

- 05b928ea: [internal] Rejig how we do JSON completion & Hover
- 5916a6ec: Use CURSOR variable instead of hardcoded string
- Updated dependencies [05ae5ea8]
- Updated dependencies [3e69d732]
- Updated dependencies [26215724]
- Updated dependencies [73758ba1]
- Updated dependencies [5e8a2bfe]
- Updated dependencies [05b928ea]
- Updated dependencies [1f54be13]
- Updated dependencies [1083b2bc]
- Updated dependencies [a579d59e]
- Updated dependencies [5a2caaee]
- Updated dependencies [d2b5942a]
  - @shopify/theme-check-common@3.3.0
  - @shopify/liquid-html-parser@2.1.2

## 2.2.2

### Patch Changes

- Updated dependencies [16e2f37]
  - @shopify/theme-check-common@3.2.2

## 2.2.1

### Patch Changes

- Updated dependencies [4a18a78]
  - @shopify/theme-check-common@3.2.1

## 2.2.0

### Minor Changes

- add2445: [Internal] Add better building blocks for dealing with `{% schema %}` content

### Patch Changes

- f09c923: Preload theme files on file open instead of on rename
- 0b7534b: Add a way to disable the theme preload on boot

  The `themeCheck.preloadOnBoot` (default: `true`) configuration / initializationOption can be set to `false` to prevent the preload of all theme files as soon as a theme file is opened.

  We'll use this to disable preload in admin.

- 9a07208: [Bug fix] Metafield definitions should use `namespace.key` for auto-completion
- Updated dependencies [3f7680e]
- Updated dependencies [add2445]
- Updated dependencies [8a0bf78]
- Updated dependencies [7a6dfe8]
- Updated dependencies [7317830]
- Updated dependencies [c4813ff]
- Updated dependencies [c4813ff]
- Updated dependencies [b558bfe]
- Updated dependencies [9a07208]
- Updated dependencies [f09c923]
  - @shopify/theme-check-common@3.2.0
  - @shopify/liquid-html-parser@2.1.1

## 2.1.0

### Minor Changes

- b431db7: Add `ValidateSchemaName` check
- 8f3bc18: Add "block" or "blocks" completion for the `content_for` Liquid tag (Thanks @Smintfy)
- 568d53b: Add support for the `content_for` Liquid tag
- 6014dfd: Support metafield auto-completion based on .shopify/metafields.json file
  - The metafield definitions can be fetched from Admin API
  - The format of the JSON needs to be the following:

  ```
  {
      "<definition_group>": [
          {
              "name": "...",
              "namespace": "...",
              "description": "...",
              "type": {
                  "category": "...",
                  "name": "..."
              },
          },
          ...
      ],
      ...
  }
  ```

  The definition group needs to be one of the following:
  - 'article'
  - 'blog'
  - 'brand'
  - 'collection'
  - 'company'
  - 'company_location'
  - 'location'
  - 'market'
  - 'order'
  - 'page'
  - 'product'
  - 'variant'
  - 'shop'

### Patch Changes

- 04a3275: Gate the `{Asset,Snippet}RenameHandler` behind the `workspace.applyEdit` client capability
- Updated dependencies [b431db7]
- Updated dependencies [568d53b]
- Updated dependencies [568d53b]
- Updated dependencies [6014dfd]
  - @shopify/theme-check-common@3.1.0
  - @shopify/liquid-html-parser@2.1.0

## 2.0.0

### Major Changes

- 4b574c1: [Breaking] Replace absolute path concerns with URIs

  This implies a couple of changes:
  - `Config` now holds a `rootUri` instead of `root` path.
  - `loadConfig` injections needs to change their return value accordingly
  - In checks,
    - The context helper `absolutePath` has been replaced by `toUri`
    - The context helper `relativePath` has been replaced by `toRelativePath`
  - `SourceCode` objects now hold a `uri` instead of a `path`
  - `toSourceCode` now accepts a `uri` instead of a `path`

- 4b574c1: [Breaking] Replace fs-based dependency injection by an AbstractFileSystem injection

  ```diff
  + class FileSystemImpl implements AbstractFileSystem {
  +   /* ... */
  + }

  startServer(worker, {
  - findRootURI,
  - fileExists,
  - fileSize,
  - getDefaultTranslationsFactory,
  - getDefaultLocaleFactory,
  - getDefaultSchemaTranslationsFactory,
  - getDefaultSchemaLocaleFactory,
  - getThemeSettingsSchemaForRootURI,
  + fs: new FileSystemImpl(),
    loadConfig,
    log,
    themeDocset,
    jsonValidationSet,
  })
  ```

### Minor Changes

- 5fab0e9: Add on snippet rename automatic refactor support

  When `snippets/*.liquid` files are renamed, we'll change all the old references to point to the new files:
  - `{% render 'oldName' %}` -> `{% render 'newName' %}`
  - `{% include 'oldName' %}` -> `{% include 'newName' %}`

- 5fab0e9: Add on asset rename automatic refactor support

  When `assets/*` files are renamed, we'll change all the old references to point to the new files:
  - `{{ 'oldName.js' | asset_url }}` -> `{{ 'newName.js' | asset_url }}`
  - `{% echo 'oldName.js' | asset_url %}` -> `{% echo 'newName.js' | asset_url %}`

  Works with `.(js|css).liquid` asset files as well.

### Patch Changes

- Updated dependencies [4b574c1]
- Updated dependencies [4b574c1]
- Updated dependencies [5fab0e9]
  - @shopify/theme-check-common@3.0.0

## 1.14.0

### Minor Changes

- a0ba46d: Add Liquid tag snippet completion
  - Accept the completion item for `if` and get `{% if ${1:condition} %}\n  $0\n{% endif %}` with tabulated placeholders
    - `${1:condition}` is the first placeholder, press tab to reach the next one
    - `$0` is the last one
  - This kind of completion works for every Liquid tag and is powered by the syntax snippets on https://shopify.dev
  - The snippets are smart depending on context:
    - Will infer whitespace stripping characters based on context
    - Will not snippet complete `{%` and `%}` if inside a `{% liquid %}` tag
    - Will not snippet complete if markup is already present in the tag definition

- e36ed42: Improve HTML attribute auto-completion
  - Add `=""` to attributes that should have a value when relevant
  - Override entire attribute even if the cursor was in the middle of it

- 9bff5bd: Support renaming liquid variable names
  - only renames liquid variables enclosed within liquid tags

## 1.13.1

### Patch Changes

- c664d52: Fix HTML element close tag auto-insertion inside Liquid branches
- Updated dependencies [c664d52]
  - @shopify/liquid-html-parser@2.0.5
  - @shopify/theme-check-common@2.9.2

## 1.13.0

### Minor Changes

- b5a2fbc: Add HTML element name rename support

  Press `F2` on an HTML element name to rename its open/close pairs in a safe manner. No setting required.

  ```liquid
  {% # before rename %}
  <div>
    <!--
      press F2 on this `div` and have both the open and close parts be renamed at the same time
    -->
    <div></div>
    <div></div>
    <div></div>
  </div>

  {% # after rename %}
  <section>
    <div></div>
    <div></div>
    <div></div>
  </section>
  ```

- 474b859: Add linked editing support for HTML element names

  Just like for [HTML in VS Code](https://code.visualstudio.com/updates/v1_52#_html), this feature is enabled by the `editor.linkedEditing` VS Code setting:

  ```json
  "editor.linkedEditing": true
  ```

  When enabled, this will make it so you can rename open/close pairs as you are typing.

- d1f9fef: Add support for HTML Element close tag auto-insertion

  ```liquid
  {% # type this %}
  <div>
  {% # get this, with cursor at | %}
  <div>|</div>
  ```

- a946a4e: Add tupled highlighting of HTML element names and Liquid blocks

  When you hover over a HTML tag open, the close tag is highlighted and vice-versa.

  ```html
  <div>
    <!-- this div gets highlighted -->
    <div></div>
  </div>
  <!-- with this one-->
  ```

  When you hover over a Liquid block open, the close block is highlighted (and branches if any).

  ```liquid
  {% # this if, elsif, else, endif all get highlighted together %}
  {% if cond %}
  {% elsif cond %}

  {% else %}

  {% endif %}
  ```

### Patch Changes

- 28a5d31: Fix completion of variables inside `{% liquid %}` tag expressions
- 264321f: Remove `endliquid` as suggested auto-completion
- f0f9ec2: Add syntax to hover definitions

  Now when hovering over a liquid tag or filter we'll show syntax information if
  we have it available.

- f96425e: Fixed autocomplete for snippets where the file contained multiple periods
- Updated dependencies [1c73710]
- Updated dependencies [d1f9fef]
- Updated dependencies [70e2241]
  - @shopify/liquid-html-parser@2.0.4
  - @shopify/theme-check-common@2.9.1

## 1.12.1

### Patch Changes

- Updated dependencies [457f9cb]
- Updated dependencies [edb7f2e]
  - @shopify/theme-check-common@2.9.0

## 1.12.0

### Minor Changes

- d7c6204: Expose the `parseJSON` API in `@shopify/theme-language-server-common`

## 1.11.3

### Patch Changes

- Updated dependencies [bb79d83]
  - @shopify/theme-check-common@2.7.0

## 1.11.2

### Patch Changes

- Updated dependencies [ff78229]
  - @shopify/theme-check-common@2.6.0

## 1.11.1

### Patch Changes

- ec1fbd7: The comment object should be available to section files
- Updated dependencies [ec1fbd7]
  - @shopify/theme-check-common@2.5.1

## 1.11.0

### Minor Changes

- 03b41e1: Breaking: `jsonValidationSet`'s schemas public API change

  Now takes a function of the following signature:

  ```ts
  interface JsonValidationSet = {
    schemas: (context: 'theme' | 'app') => Promise<SchemaDefinition[]>
  }
  ```

  Reason being we want to support `fileMatch` overloading of `blocks/*.liquid` files and we needed a way to identify which context you're in.

  Unfortunately, the JSON schema for `blocks/*.liquid` files in theme app extensions isn't the same one we have in themes. There doesn't seem to be a way to unify them either.

- 03b41e1: Add support for the schemas manifest on Shopify/theme-liquid-docs

  Shopify/theme-liquid-docs now supports composable JSON schemas (with relative paths). To solve the `blocks/*.liquid` file match JSON schema overload depending on the context (`app` or `theme`), we defined two manifests that describe the schemas required by your solution and define the fileMatch rules:
  - [manifest_theme.json](https://github.com/Shopify/theme-liquid-docs/blob/main/schemas/manifest_theme.json)
  - [manifest_theme_app_extension.json](https://github.com/Shopify/theme-liquid-docs/blob/main/schemas/manifest_theme.json)

  `@shopify/theme-check-docs-updater` now reads those manifests and downloads the tree of dependency that they require. We will no longer need to make new theme-tools releases whenever we add new schemas. We'll be able to dev them and their file associations directly from Shopify/theme-liquid-docs and have downstream consumers updated automatically (the same way docs are automatically updated).

- 03b41e1: Breaking: the `Config` object requires a `context` property.

  This is mostly for internal use, but documented here anyway.

### Patch Changes

- Updated dependencies [03b41e1]
- Updated dependencies [03b41e1]
- Updated dependencies [03b41e1]
  - @shopify/theme-check-common@2.5.0

## 1.10.0

### Minor Changes

- 767d223: Breaking: Redesign `jsonValidationSet` public API

  (Only breaking for in-browser packages, node packages are still batteries-included)

  Before:

  ```ts
  type JsonValidationSet = {
    sectionSchema(): Promise<string>;
    translationSchema(): Promise<string>;
    validateSectionSchema(): Promise<ValidateFunction>;
  };
  ```

  After:

  ```ts
  type URI = string;

  type SchemaDefinition = {
    uri: string;
    fileMatch?: string[];
    schema: Promise<string>;
  };

  type JsonValidationSet = {
    schemas: SchemaDefinition[];
  };
  ```

  We’re getting rid of [ajv](https://ajv.js.org/) and we’ll use [vscode-json-languageservice](https://github.com/microsoft/vscode-json-languageservice) in Theme Check instead. That dependency is required by the language server anyway, might as well reuse it instead of depending on a totally different solution for validation. We'll also get better reporting of Syntax Errors because the parser used by `vscode-json-languageservice` is better.

  Moreover, this new design leaves space for `$ref` support.

### Patch Changes

- Updated dependencies [767d223]
- Updated dependencies [767d223]
  - @shopify/theme-check-common@2.4.0

## 1.9.0

### Minor Changes

- 8e3c7e2: Make translation completion fuzzy
- 8e3c7e2: Add `t:` translation completion and hover support in section and theme block `{% schema %}` tags
- 8e3c7e2: Breaking: add `getDefaultSchema{Locale,Translations}(Factory)?` dependencies

  To be used to power `MatchingTranslations` for [Schema translations](https://shopify.dev/docs/storefronts/themes/architecture/locales/schema-locale-files).

  To be used to power Schema translations code completion and hover in section and theme block `{% schema %}` JSON blobs.

### Patch Changes

- 8e3c7e2: Theme translation completion now appends parameters

  For example, if your translation look like this:

  ```json
  {
    "items": {
      "one": "{{ count }} item",
      "other": "{{ count }} items"
    }
  }
  ```

  Then we’ll complete like this:

  ```liquid
  {{ 'items' | t: count: count }}
  ```

- 8e3c7e2: Add `:` as a completion trigger character
- 8e3c7e2: Unify parseJSON usage
- 8e3c7e2: Fix offering of standard translations options when the default translation file is open
- Updated dependencies [8e3c7e2]
- Updated dependencies [8e3c7e2]
- Updated dependencies [8e3c7e2]
  - @shopify/theme-check-common@2.3.0

## 1.8.3

### Patch Changes

- @shopify/theme-check-common@2.2.2

## 1.8.2

### Patch Changes

- Updated dependencies [8710bde]
  - @shopify/theme-check-common@2.2.1

## 1.8.1

### Patch Changes

- @shopify/theme-check-common@2.2.0

## 1.8.0

### Minor Changes

- 042f1e0: Breaking: internal rename of `schemaValidators` to `jsonValidationSet`

  This breaks the browser dependencies public API (for `startServer` and `runChecks`) and will thus require some code changes in those contexts.

  The node packages absorb the dependency injection and are not breaking.

- 042f1e0: Add section schema and translation file JSON completion and hover support

  JSON object authoring and editing should be better in the following contexts:
  - `sections/*.liquid` `{% schema %}` bodies
  - `locales/*.json` files

  Hovering over any key in any translation file will show the path of the translation key (for easy copy and paste).

  Pluralized strings and `_html` support is baked into the feature.

- a9ae65f: Add Language Server and Theme Check support for checkout.liquid objects

### Patch Changes

- Updated dependencies [042f1e0]
- Updated dependencies [a9ae65f]
  - @shopify/theme-check-common@2.1.0

## 1.7.7

### Patch Changes

- @shopify/theme-check-common@2.0.4

## 1.7.6

### Patch Changes

- @shopify/theme-check-common@2.0.3

## 1.7.5

### Patch Changes

- 617b766: Add parser support for trailing commas at the end of Liquid tags and filters
- Updated dependencies [0990c47]
- Updated dependencies [617b766]
  - @shopify/liquid-html-parser@2.0.3
  - @shopify/theme-check-common@2.0.2

## 1.7.4

### Patch Changes

- Updated dependencies [fa02f1b]
- Updated dependencies [8f19b87]
  - @shopify/liquid-html-parser@2.0.2
  - @shopify/theme-check-common@2.0.1

## 1.7.3

### Patch Changes

- 7459e14: Fix hover for liquid schema and style tags

## 1.7.2

### Patch Changes

- 8451075: `package.json` and README cleanups
- Updated dependencies [8451075]
- Updated dependencies [8451075]
  - @shopify/theme-check-common@2.0.0
  - @shopify/liquid-html-parser@2.0.1

## 1.7.1

### Patch Changes

- Updated dependencies [636895f]
- Updated dependencies [636895f]
- Updated dependencies [aeb9b3f]
- Updated dependencies [636895f]
  - @shopify/theme-check-common@1.22.0
  - @shopify/liquid-html-parser@2.0.0

## 1.7.0

### Minor Changes

- 772a1ce: Update `translation-key-exists` check and intelligent code completion to always stay up-to-date with Shopify translation keys
- b05a6a8: Add support for the following Language Server configurations:
  - `themeCheck.checkOnOpen`
  - `themeCheck.checkOnSave`
  - `themeCheck.checkOnChange`

  This is mostly for backward compatibility and to not be annoying :)

### Patch Changes

- Updated dependencies [772a1ce]
- Updated dependencies [b05a6a8]
  - @shopify/theme-check-common@1.21.0

## 1.6.0

### Minor Changes

- a120393: Add better auto-closing UX for Liquid pairs
  - Type `{{` get `{{ | }}` (cursor at `|`)
  - Type `{{-` get `{{- | -}}`
  - Type `{%` get `{% | %}`
  - Type `{%-` get `{%- | -%}`
  - Add a `-` on one side, only that side is affected
  - See [PR](https://github.com/Shopify/theme-tools/pull/242) for video
  - Only for `shopifyLiquid.themeCheckNextDevPreview`

## 1.5.1

### Patch Changes

- 79b0549: Add `app` object support for theme app extensions
- Updated dependencies [79b0549]
- Updated dependencies [ac1deb4]
  - @shopify/theme-check-common@1.20.1

## 1.5.0

### Minor Changes

- 78813ea: Add hover and completion support for theme, section and block settings

### Patch Changes

- 78813ea: Fix root finding for theme app extensions without a config file
- Updated dependencies [78813ea]
  - @shopify/liquid-html-parser@1.1.1
  - @shopify/theme-check-common@1.20.0

## 1.4.6

### Patch Changes

- Updated dependencies [d9f3063]
  - @shopify/theme-check-common@1.19.0

## 1.4.5

### Patch Changes

- Updated dependencies [fe54680]
- Updated dependencies [e00c319]
  - @shopify/theme-check-common@1.18.2

## 1.4.4

### Patch Changes

- aa33c5f: Fix hover, completion and `UndefinedObject` reporting of `{% increment var %}` and `{% decrement var %}`
- Updated dependencies [0d71145]
- Updated dependencies [aa33c5f]
- Updated dependencies [0d71145]
  - @shopify/liquid-html-parser@1.1.0
  - @shopify/theme-check-common@1.18.1

## 1.4.3

### Patch Changes

- dacdd9f: Add blocks/ files contextual completion, hover and UndefinedObject support
- Updated dependencies [96d4d5e]
- Updated dependencies [dacdd9f]
  - @shopify/theme-check-common@1.18.0

## 1.4.2

### Patch Changes

- dbd5fb0: Fix document links and translation reporting for setups with custom root

## 1.4.1

### Patch Changes

- 54a9075: Revert the detail info in completion items, this causes weird things in VS Code

## 1.4.0

### Minor Changes

- b27d8c7: Fixed type definition of fileSize

### Patch Changes

- 23c84af: Change the completion item label for translation keys to include the quotes and translation filter
- 73a65e0: Add `detail` info to Liquid Completion Items

## 1.3.3

### Patch Changes

- Updated dependencies [2cf7a11]
- Updated dependencies [2cf7a11]
  - @shopify/theme-check-common@1.17.0

## 1.3.2

### Patch Changes

- 8d35241: Fix `paginate` object completion, hover and `UndefinedObject` reporting
- 201f30c: Add support for `{% layout none %}`
- c0298e7: Fix `recommendations` completion, hover and `UndefinedObject` reporting
- 6fad756: Fix `predictive_search` completion, hover and `UndefinedObject` reporting
- fc86c91: Fix `form` object completion, hover and `UndefinedObject` reporting
- Updated dependencies [8d35241]
- Updated dependencies [201f30c]
- Updated dependencies [c0298e7]
- Updated dependencies [6fad756]
- Updated dependencies [fc86c91]
  - @shopify/theme-check-common@1.16.1

## 1.3.1

### Patch Changes

- f35feb4: Fix available objects list of completion provider
- d71a5e2: Fix completion, hover and UndefinedObject reporting of tablerowloop and forloop variables
- Updated dependencies [279a464]
- Updated dependencies [d71a5e2]
  - @shopify/theme-check-common@1.16.0

## 1.3.0

### Minor Changes

- eb630b1: Add Shopify Reference links at the bottom of Liquid Hover and Completion items

### Patch Changes

- Updated dependencies [6c2c00f]
- Updated dependencies [f1a642f]
  - @shopify/theme-check-common@1.15.0

## 1.2.1

### Patch Changes

- Updated dependencies [b7514f4]
  - @shopify/theme-check-common@1.14.1

## 1.2.0

### Minor Changes

- 380b273: Add `RenderSnippetCompletionProvider`

### Patch Changes

- Updated dependencies [beeb85f]
- Updated dependencies [a05aebb]
  - @shopify/theme-check-common@1.14.0

## 1.1.0

### Minor Changes

- 7457f2c: Add `TranslationCompletionProvider`
- 7457f2c: Add `TranslationHoverProvider`

## 1.0.2

## 1.0.1

### Patch Changes

- 14b9ee2: Fixup package.json configs
- Updated dependencies [14b9ee2]
  - @shopify/theme-check-common@1.13.1

## 1.0.0

### Major Changes

- 319bcf1: `@shopify/theme-language-server` initial release

### Minor Changes

- 25b79f0: Rename LiquidDrop -> LiquidVariableLookup
- acfac68: Rename `liquid-language-server-*` packages to `theme-language-server-*`

### Patch Changes

- 8cd0b54: Fix hover support for section objects
- f3cda64: Fixup LSP linting non LiquidHTML | JSON files
- 4bb4b8d: Fixup `end*` Liquid tag completion
- Updated dependencies [441a8c5]
- Updated dependencies [c00e929]
- Updated dependencies [972c26c]
- Updated dependencies [25b79f0]
- Updated dependencies [f3cda64]
- Updated dependencies [b1b8366]
- Updated dependencies [02f4731]
- Updated dependencies [c00e929]
- Updated dependencies [c00e929]
- Updated dependencies [12c794a]
- Updated dependencies [b1b8366]
- Updated dependencies [b1b8366]
- Updated dependencies [c00e929]
  - @shopify/theme-check-common@1.13.0
  - @shopify/liquid-html-parser@1.0.0

# @shopify/liquid-language-server-common

## 1.7.1

### Patch Changes

- e8d569d: Subscribe to open/close notifications
- Updated dependencies
- Updated dependencies [5479a63]
- Updated dependencies [5479a63]
  - @shopify/theme-check-common@1.12.1
  - @shopify/prettier-plugin-liquid@1.2.3

## 1.7.0

### Minor Changes

- 5ba20bd: Add HtmlAttributeValueCompletionProvider
- 5ba20bd: Implemented `fileSize` dependency to enable asset size checks
- 5ba20bd: Add documentation on hover for intelligent code completion

### Patch Changes

- Updated dependencies [5ba20bd]
- Updated dependencies [5ba20bd]
- Updated dependencies [5ba20bd]
- Updated dependencies [5ba20bd]
- Updated dependencies [5ba20bd]
  - @shopify/theme-check-common@1.12.0

## 1.6.0

### Minor Changes

- 8f2270f: Fixed: type of docset entry data rendered
- 6bad30d: Introduce Intelligent Code Completion foundations + Liquid tags completion provider
- 57f28a6: Bump `@shopify/theme-check-common` to v1.9.0

### Patch Changes

- f369925: Add ObjectCompletionProvider

## 1.5.0

### Minor Changes

- 57f28a6: Bump `@shopify/theme-check-common` to v1.9.0

## 1.4.1

### Patch Changes

- 28c8f88: Bump theme-check-common to v1.7.1

## 1.4.0

### Minor Changes

- 0c50ec1: Bump theme-check to v1.6.0
  - e0c131a: Breaking: `SourceCode` can take `ast: AST[T] | Error`, where `Error` is a parsing error
  - 9e99728: Add `UnusedAssign`
  - f99c896: Add `LiquidHTMLSyntaxError`
  - e0c131a: Add `JSONSyntaxError`
  - ccd5146: Add `DeprecatedLazysizes`
  - c715fbe: Add `ImgWidthAndHeight`
  - 9e99728: Add `RequiredLayoutThemeObject`
  - edd8925: Add `DeprecateBgsizes`

- 08003be: Add support for Document Links
- 17668ba: Add suggestion quickfix support
- b2b0d5f: Add link to diagnostic documentation when available
- 17668ba: Add fix quickfix support
- 4e9d7c6: Add a "autofix" `source.fixAll` code action provider
- 2f86338: Add `themeCheck/runChecks` ExecuteCommandProvider

## 1.3.3

### Patch Changes

- 81ec8c2: Normalize paths and URIs across platforms

## 1.3.2

### Patch Changes

- d16de84: Bump theme-check-common to v1.5.1

## 1.3.1

### Patch Changes

- d63cadb: Bump theme-check-common to v1.4.1

## 1.3.0

### Minor Changes

- 6f5c92c: Start listening for workspace/did{Create,Rename,Delete}Files notifications
- Bump @shopify/theme-check-common to v1.4.0
  - Adds new check: `TranslationKeyExists`

## 1.2.2

### Patch Changes

- Use buffer value of default translations before the injected value

## 1.2.1

### Patch Changes

- d4682a6: Reexport theme-check-common interfaces

## 1.2.0

### Minor Changes

- 19efbcf: Bump theme-check to v1.2.0
  - Adds MatchingTranslations check
  - Adds `{% # theme-check-disable %}`

## 1.1.0

### Minor Changes

- a35a0b1: Add Basic TextDocumentSync + PublishDiagnostic support

## 1.0.0

### Major Changes

- ed0e93e: Initial release
