# Contributing to Theme Tools

## This repository is a mirror

Shopify develops Theme Tools in its monorepo. This repository is a public, read-only mirror of it:
after each change merges there, a bot publishes it here as a pull request from the
`world-mirror/main` branch and merges it once the checks pass.

- **We don't accept pull requests here.** A pull request from a fork is closed automatically, with
  a link to this file. We can't merge it, because the next update from the monorepo would replace
  it.
- **Issues are open.** Report a bug or ask for a feature in
  [issues](https://github.com/Shopify/theme-tools/issues/new/choose). A clear issue with a small
  example is the best way to get a change made.
- **When a fix for your issue ships,** the mirror's pull request says `Fixes #<number>`, and
  GitHub closes your issue when that pull request merges.
- **Releases** still publish from this repository's `main`, to the same places as before.

## Reporting issues

1. **Check for existing issues.** Search the open and closed issues first.
2. **Choose the right template.** Use the bug report or the feature request template.
3. **Write a clear title** that sums up the problem or the idea.
4. **Describe it in detail.** For a bug, give the Liquid or JSON that causes it, the steps to
   reproduce it, the error message, what you expected and what happened. Screenshots help.
5. **Include your environment:** the package or extension version, your operating system, your
   Node.js version, and your editor or browser if it matters.

## Building and testing locally

You can still build and run everything here, for example to reproduce a bug or to try a fix
before you describe it in an issue.

1. Clone the repository: `git clone https://github.com/Shopify/theme-tools.git`
2. Install the dependencies: `cd theme-tools && pnpm install`
3. Build the packages: `pnpm build`
4. Run the tests: `pnpm test` for TypeScript, and `cargo test --workspace` for Rust.

### Debugging the VS Code extension

Add a breakpoint in any package the extension uses and press `F5` in VS Code. A development
instance opens with your build.

### The CodeMirror playground

`pnpm playground` starts a browser with `@shopify/theme-language-server-browser`.

### VS Code for the Web

`pnpm dev:web` starts `@vscode/test-web` in Chrome with the extension loaded. For better
debugging, use the `Run Web Extension` launch configuration in the desktop app instead.

### Trying JSON Schema changes from Shopify/theme-liquid-docs

1. With VS Code closed, go to your clone of Shopify/theme-liquid-docs and run
   `export SHOPIFY_TLD_ROOT=$(pwd)`.
2. Go to your clone of this repository.
3. Run `theme-docs download`, then `code .`. Run `theme-docs download` again after each change.
4. Debug the extension or the playground as usual.

## Code of conduct

Everyone who takes part in issues follows our [Code of Conduct](./code-of-conduct.md).
