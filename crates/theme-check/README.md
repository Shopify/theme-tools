# theme-check

Theme Check, the linter for Shopify themes, in Rust. It's a port of
[`@shopify/theme-check-node`](../../packages/theme-check-node)
and the packages it uses: the checks, their config, the theme graph and the Liquid HTML parser.
It reports the same offenses, with the same messages, positions and fixes.

Both implementations run the same [executable specs](../../specs):
every check spec in `specs/checks`, every graph spec in `specs/graph` and every parser spec in
`specs/parser`. They also hold LiquidSyntaxError to Ruby Liquid with the same corpus, in
[`liquid-syntax-error/parity`](../../packages/theme-check-common/src/checks/liquid-syntax-error/parity):
it reports an error exactly when Ruby Liquid does.

## Crates

- `liquid-ast`: the syntax tree, as `@shopify/liquid-html-parser` builds it.
- `liquid-parser`: the parser.
- `theme-check`: the checks, the runner, config loading, the theme graph and the CLI.

They're released together, with the same version.

## The library

```rust
let report = theme_check::check("path/to/theme".as_ref(), None)?;
for offense in &report.offenses {
    let line = offense.start.line + 1;
    println!("{}:{line} {}: {}", offense.path.display(), offense.check, offense.message);
}
```

`check` uses the theme's `.theme-check.yml` unless it's given a config path. `fix` writes the
safe fixes to disk.

A `Checker` checks the files you give it, in a `MemoryFs` or a `FileSystem` of your own:

```rust
use theme_check::{Checker, MemoryFs};

let fs: MemoryFs = [("/theme/snippets/a.liquid", "{{ 'x' | nope }}")]
    .into_iter()
    .collect();
let report = Checker::new()
    .checks(theme_check::checks().filter(|c| c.code == "UnknownFilter"))
    .run(&fs, "/theme")?;
```

It also takes the docs, schemas, check settings, files to ignore and a thread count. Without
them, it runs the recommended checks on every core, with the docs and schemas downloaded from
theme-liquid-docs. Checks of your own walk the AST, as in the
[crate docs](https://docs.rs/theme-check).

`Checker::new().mode(Mode::App)` checks a theme app extension, as `.theme-check.yml`'s
`context: app` does. The default is a theme.

`checker.run_files(&fs, "/theme", ["sections/header.liquid"])` checks only the files it names,
such as the files being edited. It still reads every file of the theme, so the checks that look at
other files, like the locales, the snippets that a file renders and the theme graph, find them.
Each named file gets the offenses that `run` reports for it, in the same order.

`checker.cancelable(&|| stop.load(Relaxed)).run(&fs, "/theme")` stops between files once the
closure returns true, with an error whose `is_cancelled()` is true. `run_files` can be cancelled
the same way.

`Checker::new().cache(bytes)` keeps the parse and the JSON validation of each file between runs,
up to `bytes` bytes of the text that they were made from. A run still reads every file, and it
reuses the work of each file whose path and text didn't change, so a theme is checked again
faster after a few of its files change. The parse of a file takes about 10 to 40 times as much
memory as its text. Without `cache`, a checker keeps nothing.

## The CLI

In this repository:

```sh
cargo run --release -p theme-check -- <root> [configPath]
cargo run --release -p theme-check -- <root> [configPath] --autofix
```

Like theme-check-node's `cli.ts`, it prints the offenses, the config and the theme's files as
JSON on stdout. `--autofix` fixes the files instead, and prints nothing. It's for the tests and
for comparing with theme-check-node, so it isn't published.

## Development

```sh
cargo test
```

It runs the unit tests and the specs. To change what a check or the parser does, change its spec
first, then the TypeScript and the Rust.

Ported code keeps the TypeScript's behavior, quirks included, with a few rules:

- AST positions are UTF-8 byte offsets. Offenses and the theme graph report UTF-16 positions, as
  TypeScript does.
- JS semantics that offenses depend on are in `js.rs`: truthiness, `key in v`, `Object.entries`
  and string conversion. JSON objects keep their key order (`preserve_order`), and
  `json::js_insert` puts integer-like keys first, as JS does.
- A `Map` or `Set` whose iteration order matters is a `Vec` with a `HashMap` or `HashSet`.
- Where TypeScript throws, a check returns `Err(CheckError)`. The runner stops that check on that
  file, as TypeScript's `onError` does.
- A simplification with a known limit is marked with a `ponytail:` comment.

Release versions come from changesets. Add a changeset for `theme-check-rs`, the private
package in `crates/theme-check/package.json`, and the release sets that version in `Cargo.toml`.
