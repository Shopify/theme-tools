This document explains how to change the Liquid syntax highlighting grammar and see the effect of your changes.

 * [Where the grammar lives](#where-the-grammar-lives)
 * [Overview](#overview)
 * [Testing in Visual Studio Code](#testing-in-visual-studio-code)
    * [Setup](#setup)
    * [Visual development](#visual-development)
    * [Unit Testing](#unit-testing)
 * [Helpful Resources](#helpful-resources)

## Where the grammar lives

The source of the grammar is [`packages/liquid-tm-grammar`](https://github.com/Shopify/theme-tools/tree/main/packages/liquid-tm-grammar) in [Shopify/theme-tools](https://github.com/Shopify/theme-tools). The Shopify Liquid VS Code extension in that repository bundles it.

[Shopify/liquid-tm-grammar](https://github.com/Shopify/liquid-tm-grammar) keeps the built grammar that GitHub Linguist uses, and is updated after Theme Tools releases a new version of it. Shopify/theme-tools is a read-only mirror of Shopify's monorepo, so report a bug or ask for a change in its [issues](https://github.com/Shopify/theme-tools/issues). The steps below build and test the grammar in a clone of Shopify/theme-tools.

## Overview

Much like [microsoft/TypeScript-TmLanguage](https://github.com/microsoft/TypeScript-TmLanguage), the `.tmLanguage` files are maintained in [YAML](https://yaml.org/) to make them easier to consume and edit by humans.

The `grammars/*.tmLanguage.json` files are _generated_ by the build from the YAML files and are _not_ maintained manually. Commit them with the YAML change that produced them.

## Testing in Visual Studio Code

### Setup

Visual Studio Code only lets you debug _extensions_, so you test the grammar with the VS Code extension in Shopify/theme-tools.

1. Clone [Shopify/theme-tools](https://github.com/Shopify/theme-tools):

   ```sh
   git clone https://github.com/Shopify/theme-tools.git
   ```

2. Install the dependencies and build the packages, at the root of the clone:

   ```sh
   cd theme-tools
   pnpm install
   pnpm build
   ```

### Visual development

1. Open the `theme-tools` folder in VS Code.

2. Press `F5` (or Run > Start Debugging), with the `Debug Node Extension` launch configuration.

   Its build turns the grammar's YAML into `packages/liquid-tm-grammar/grammars/*.tmLanguage.json`, then copies those files into the extension's `dist/grammars`.

3. In the `[Extension Development Host]` window, open the `packages/liquid-tm-grammar/tests/cases` folder. Open any `*.liquid` file.

4. In the other window, change any of the grammar's YAML files.

5. Restart the debug session (`⇧⌘F5`, or Run > Restart Debugging), so that the build runs again.

   You should see the result of your changes in the `[Extension Development Host]` window.

6. Repeat steps 4 and 5 until satisfied.

It is highly recommended you setup [VS Code's Scope inspector](https://code.visualstudio.com/api/language-extensions/syntax-highlight-guide#scope-inspector). This will greatly help you debug your changes.

### Unit Testing

Turns out this is kind of hard to test. The folks at Microsoft have a text-based workflow that involves committing "baseline" outputs for a series of files. We're doing the same here.

Run these commands at the root of `theme-tools`.

1. Make changes to any of the YAML files.

2. Build the JSON files and generate new traces:

   ```sh
   pnpm --filter @shopify/liquid-tm-grammar build
   pnpm --filter @shopify/liquid-tm-grammar test
   ```

   The tests compare the traces in `packages/liquid-tm-grammar/tests/generated/*.baseline.txt` with the accepted baselines in `packages/liquid-tm-grammar/tests/baselines`.

3. Look at the diff between your changes and the accepted baselines:

   ```sh
   pnpm --filter @shopify/liquid-tm-grammar test:diff
   ```

4. Repeat steps 1 to 3 until satisfied.

5. Accept and commit the changes as the new baselines:

   ```sh
   pnpm --filter @shopify/liquid-tm-grammar test:accept
   git add packages/liquid-tm-grammar/tests/baselines packages/liquid-tm-grammar/grammars
   ```

6. Add a changeset for `@shopify/liquid-tm-grammar` and `theme-check-vscode` that describes the highlighting change, so that the next release ships it:

   ```sh
   pnpm changeset add
   ```

To add a test, add a `*.liquid` file to `packages/liquid-tm-grammar/tests/cases`, then run the tests. They fail for a case that has no baseline yet. Check its trace in `tests/generated`, then accept it as the new baseline.

## Helpful Resources

- [Official documentation on TextMate language grammars](https://macromates.com/manual/en/language_grammars#naming_conventions)

  For when you want to learn more about what the fields are and how they work. You should take an afternoon reading this entire page and taking notes. This is going to go a long way.

- [List of convention for scope names](https://www.sublimetext.com/docs/scope_naming.html)

  Don't know what `name` to give to a token so that it gets highlighted properly by default themes? This reference should guide you.

- [Visual Studio Code Syntax Highlighting Guide](https://code.visualstudio.com/api/language-extensions/syntax-highlight-guide)

  * [Scope Inspector Documentation](https://code.visualstudio.com/api/language-extensions/syntax-highlight-guide#scope-inspector)

    This section is particularly helpful when you want to debug interactively and see the result of your changes.

- [Official documentation on TextMate scope selectors](https://macromates.com/manual/en/language_grammars#naming_conventions)

  For when you want to understand styling. It's a bit less important.
