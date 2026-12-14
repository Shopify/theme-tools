# @shopify/liquid-html-parser

## 2.13.0

### Minor Changes

- Add `parse_liquid_strict` to `liquid-parser`, treat `{% javascript %}` and `{% stylesheet %}` bodies as literal raw text by default across `@shopify/liquid-html-parser` and `liquid-parser` (matching `{% schema %}` and Ruby `Liquid::Raw`), and update `StaticStylesheetAndJavascriptTags` to parse their raw bodies on demand.

### Patch Changes

- Accept the `<>` not-equal comparison operator in Liquid conditions across the TypeScript and Rust parsers and `LiquidHTMLSyntaxError`.
- Split known Liquid tag names at word boundaries when non-whitespace markup follows (such as `{% render'card' %}`, `{% when'alpha' %}`, and `{% endunless} %}`), and accept a leading `=` in `assign` tags in `LiquidSyntaxError` across TypeScript and Rust.

## 2.12.3

### Patch Changes

- 4eb8bb16: Parse block tags glued to an HTML tag name (`<a{% if x %}{% endif %}…>`) in time linear in the length of the name. Before, each glued block with an empty body looked ahead to the end of the HTML tag again, so the parse time grew with the square of the number of such blocks. The parsed nodes are unchanged.
- 6d33a8bb: Remove redundant endPos update when skipping newlines in LiquidDoc prompt content
- 33b1f3aa: Name the node that was never closed in a parse error's `unclosed` again. The hand-written parser had left it `null`, so the language server inserted the wrong closing tag when you typed `>`.
- 911a4513: Parse the body of a `style` tag inside `{% liquid %}` as Liquid statements. Before, it was one text node, so checks such as `UnusedAssign` missed the variables used there.

## 2.12.2

### Patch Changes

- 61cae020: Keep tolerant parsing proportional to the source for documents with many unclosed `{% raw %}` or `{% comment %}` tags followed by plain `endraw` or `endcomment` text. Each unclosed tag no longer searches the rest of the document again when that text appears after it.

## 2.12.1

### Patch Changes

- f1f29bdd: Parse a run of blank lines in a `{% doc %}` body in one pass when text follows it. Before, the parser looked ahead to the end of the run again from each newline in the run, so the parse time grew with the square of the number of blank lines. The parsed nodes are unchanged.
- cbe4c7f2: Keep tolerant parsing proportional to the source for documents with many unclosed `{% raw %}` or `{% comment %}` tags. Each unclosed tag no longer searches the rest of the document again, and nested comments reuse what an enclosing search found.

## 2.12.0

### Minor Changes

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

- 7cb4970d: Tokenize HTML comments as a browser does. In a comment only Liquid and the comment's close count, so a `<b`, an unbalanced quote or a nested `<!--` can no longer hide the `-->`. A comment closes on `-->` or `--!>`, and `<!-->` and `<!--->` are empty comments. Outside a comment, `-->` is text. The bodies of Liquid raw tags like `{% comment %}` are opaque to the tokenizer too, so a `<!--` or a quote in one no longer affects the rest of the file.

  **Behavior changes**
  - `<!--><div>shown</div>-->` is an empty comment, a `<div>` element and the text `-->`. It used to be one comment.
  - `<!-- a --!><p>b</p>` closes the comment at `--!>` instead of failing to parse.

  `opaqueHtmlComments` doesn't change these.

- 7cb4970d: Add a `pairDanglingCloseTags` option, off by default. Themes often open an element in each branch of a conditional and close it once after it (`{% if a %}<div class="x">{% else %}<div class="y">{% endif %}…</div>`). With the option, such a close tag becomes an `HtmlDanglingMarkerClose` when an earlier `if`, `unless` or `case` in the same scope leaves an element of that name open on every path, instead of a parse error. It pairs only with the innermost such element.
- 7cb4970d: Read `<script>` and `<style>` bodies as raw text, as a browser does: a `<` in them is JavaScript or CSS, not an HTML tag, and the element closes at its first close tag outside Liquid. So `<script>a<script>b</script>c</script>` now ends the script at the first `</script>` and reports the second as an unmatched close tag. `<svg>` still pairs nested `<svg>` elements.

  **Behavior changes**
  - A `<script>` inside a script body no longer pairs with a `</script>`. `<script>document.write('<script src="a.js"></script>');</script>` and `<script type="text/template"><script>x</script></script>` now fail to parse in `strict` mode with "Attempting to close HtmlElement 'script' before it was opened".

### Patch Changes

- c8099ba8: Find the parser's position after each HTML comment, `<script>`, `<style>` or `<svg>` element and raw Liquid tag, like `{% raw %}` or `{% comment %}`, with a binary search instead of rescanning from the first token. When a stray `{{` or `{%` in a raw Liquid tag's body runs past its end tag, re-tokenize the rest of the file only as far as the parser reads it, instead of in full. Both avoid quadratic work in files with many of these nodes.
- 320fa1fe: Trim whitespace around Liquid tags with `trimStart()`/`trimEnd()` instead of regular expressions. The trailing-whitespace regex was quadratic in the length of a whitespace run and was the single most expensive step of parsing a typical theme.
- 5b634d93: Check character codes before running regular expressions or `startsWith` in the Liquid expression tokenizer and when looking for `{{`/`{%`. Tokens and ASTs are unchanged; parsing is 5–7% faster.
- a73b174f: Parse names inherited from `Object.prototype` like any other name. `{{ constructor }}` and `{{ toString }}` were parsed as Liquid literals whose value was a JavaScript function, and `{% constructor %}` or `{% __proto__ %}` made the parser throw instead of producing an unknown tag. Recognizing literal keywords with a `switch` is also slightly faster.
- 7cb4970d: End each raw tag's body by the rule of the Liquid class that parses it, in templates and in `{% liquid %}`:
  - `{% comment %}` nests, skips the bodies of raw tags inside it, and closes on any tag named `endcomment`, so `{% endcomment xyz %}` closes it.
  - `{% raw %}`, `{% javascript %}`, `{% schema %}` and `{% stylesheet %}` close at their first end tag, extra markup included, so `{% endraw xyz %}` closes `{% raw %}`.
  - `{% doc %}` reads like `{% raw %}` but rejects a nested `{% doc %}`.
  - `{% style %}` is a block, so it nests.

  Templates that Liquid reports as never closed now fail to parse too, such as a comment whose body Liquid's tokenizer runs past the `{% endcomment %}`.

- 5aec106f: Keep Liquid raw bodies within their closing tags during tokenization, preserving following content and enclosing HTML attribute context. Reuse closing offsets for built-in tags, recover boundaries when custom tag registrations change during parsing, and keep parse time proportional to the source for documents with many raw tags.
- 34dae62b: Tokenize runs of plain text in one step instead of one character at a time. Most characters can't start a token, so the tokenizer now jumps to the next one that can.

  Tokens and ASTs are unchanged. On Dawn, Horizon and the base theme, `tokenize` is about 6× faster and `toLiquidHtmlAST`/`toLiquidAST` about 2× faster.

## 2.11.0

### Minor Changes

- 286b04fb: Accept canonical app block paths in `{% block %}` tags.

  The parser accepts `shopify://apps/<app>/blocks/<handle>/<uuid>` as a block type and keeps rejecting malformed app paths. `LiquidSyntaxError` reports arguments and content on app block paths, because app blocks render with the settings their app provides. `block.name` stays allowed.

  App block paths do not produce local theme-file document links or dependencies in the theme graph.

### Patch Changes

- 84a458be: Parse HTML attributes with whitespace around `=` (`data-ratio = '{{ r }}'`, `srcset= "…"`) as one attribute, as browsers do, instead of splitting the value into junk attributes.
- c0ae8785: Fix the end of an unclosed block in `{% liquid %}`. It ended past the end of the template, as if its end tag came after the last line. It now ends where the last line does, as an unclosed block outside `{% liquid %}` does.
- af297bab: Parse `section` as a standalone tag. Removes the hybrid block form, whose forward scan for `{% endsection %}` made files with many `section` tags parse in quadratic time.

## 2.10.2

### Patch Changes

- 9c04ccbc: Preserve quoted braces in LiquidDoc parameter types and leave incomplete string annotations unparsed so they cannot consume subsequent parameters.

## 2.10.1

### Patch Changes

- 74185263: Parse empty filter argument lists such as `{{ 'key' | t: }}`.

## 2.10.0

### Minor Changes

- 6803e99c: Adopt the hand-written `liquid-html-parser` for performance

  Replace the parser-combinator-based Liquid/HTML parser with a hand-written
  recursive-descent parser. The new parser is significantly faster, adds
  resilient parsing (it recovers from malformed input instead of bailing), and is
  adapted to the theme-tools source model. `theme-language-server-common`,
  `theme-check-common`, `prettier-plugin-liquid`, and `theme-graph` are updated to
  consume the new parser.

## 2.9.2

### Patch Changes

- b1bca3f9: Upgrade prettier to v3 (internal)

## 2.9.1

### Patch Changes

- 8f523617: Bump to TypeScript 5

## 2.9.0

### Minor Changes

- 1ebf9246: Detect and fix use of boolean expressions

### Patch Changes

- 6a1512db: Bump ohm-js to v17

## 2.8.2

### Patch Changes

- 067a75eb: Improve parsing logic around aliases

## 2.8.1

### Patch Changes

- 7ff54f02: Remove dead code

## 2.8.0

### Minor Changes

- 1a95a190: Introduce parsing support for a `@prompt` annotation within `{% doc %}` tags

## 2.7.0

### Minor Changes

- de877551: Modify parsing logic to capture leading whitespace on `description` and `example` nodes and add a `isInline` property to indicate whether content was provided inline or on a new line.

## 2.6.0

### Minor Changes

- 79c9f773: [LiquidDoc] Add parsing support for implicit descriptions.

### Patch Changes

- 10493c9d: Added `LoopNamedTags` to identify tags that provides iteration
- 9563715a: [internal] Fix typo in liquid doc parser

## 2.5.0

### Minor Changes

- c4bbf3b5: [LiquidDoc]: Add parser support for @description annotations. These can be placed anywhere within the header, and can span numerous lines.
- d9dbc265: - Support parsing incomplete content_for tags in completion context
  - Support content_for param completion
- 2db3047f: Support `render` param completion based on liquid docs
  - If you defined liquid doc parameters on a snippet, they will appear as completion options
    for parameters when rendered by a `render` tag.

- 261c2958: Support liquid doc inner tags completion + hover
  - `@param`, `@description`, `@example` will support code completion
    whenever being typed inside of `doc` tag
  - `@param`, `@description`, `@example` can be hovered to show their
    help doc

## 2.4.0

### Minor Changes

- e57979e0: Add parsing and prettier support for example node in liquiddoc
  Example:

  ```liquid
  {% doc %}
    @example
    Here is my content
  {% enddoc %}
  ```

- 8c9f5bcf: Add parsing support for optional param delimiters `[]`.
  Parameters with `[]` around a valid param name will be considered optional.
  Param names can be any alphanumeric character, `-`, or `_`.

## 2.3.2

### Patch Changes

- 841ca6d1: Update repository URL for all packages to be case sensitive

## 2.3.1

### Patch Changes

- dd0cd4d2: [Internal] Modify paramDescription to be null when empty

## 2.3.0

### Minor Changes

- ac55577a: Add prettier support for LiquidDoc {% doc %} tag and @param annotation

## 2.2.0

### Minor Changes

- 8912fab8: Update Ohm grammar for ContentFor tag to extract arguments correctly
  Update ValidContentForArguments check to report deprecated context. argument usage

## 2.1.2

### Minor Changes

- 1f54be13: Add support for incomplete filter statements

  Adds the ability to continue to parse liquid code that would otherwise be
  considered invalid:

  ```liquid
  {{ product | image_url: width: 100, c█ }}
  ```

  The above liquid statement will now successfully parse in all placeholder modes
  so that we can offer completion options for filter parameters.

## 2.1.1

### Patch Changes

- c4813ff: Fix LiquidComparison types

## 2.1.0

### Minor Changes

- 568d53b: Add support for the `content_for` Liquid tag

## 2.0.5

### Patch Changes

- c664d52: LiquidBranch nodes should always report a blockEndPosition of 0 length

## 2.0.4

### Patch Changes

- 1c73710: Fix bug where whitespace stripping character was assigned to variable
- d1f9fef: (Internal) Add `unclosed` node information to LiquidHTMLASTError
- 70e2241: Fix broken parsing of liquid attribute names

## 2.0.3

### Patch Changes

- 0990c47: Fix config validation problem that required optional settings
- 617b766: Add parser support for trailing commas at the end of Liquid tags and filters

## 2.0.2

### Patch Changes

- fa02f1b: Fix parsing of `}}` inside `{% %}` and vice-versa

## 2.0.1

### Patch Changes

- 8451075: `package.json` and README cleanups

## 2.0.0

### Major Changes

- 636895f: Add support for unclosed HTML Element nodes inside branching code

  **Breaking changes**
  - `HtmlDanglingMarkerOpen` nodes are folded into `HtmlElement` nodes
    - You can identify a node without its closing tag by looking at `blockEndPosition`

      ```js
      node.source.slice(
        node.blockEndPosition.start,
        node.blockEndPosition.end,
      ) === "";
      ```

  **Why the change**?
  - `HtmlDanglingMarkerOpen` nodes did not have children, since we added support for nodes without closing markers, we removed that node type entirely.

### Minor Changes

- 636895f: Allow 'HtmlDanglingMarkerClose' nodes to have non-dangling marker siblings

## 1.1.1

### Patch Changes

- 78813ea: Add internal-use property to DocumentNode

## 1.1.0

### Minor Changes

- 0d71145: Add `nodes` property to RawMarkupKind to allow for subtree visiting
  - Partially breaking in the sense where Liquid (not LiquidHTML) syntax errors will be reported from within scripts, styles, and JSON blobs

## 1.0.0

### Major Changes

- 02f4731: Hello world
