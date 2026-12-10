//! The `theme-check` binary on small themes: config files, output, exit codes and `--autofix`.
//! And the library's `check`, which reports what the binary does with byte positions.
//! Docs come from a local theme-liquid-docs fixture, so nothing is downloaded. Expected values
//! are theme-check-node's on the same files.
// Symlinks, and Windows paths aren't supported yet.
#![cfg(unix)]

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const DOCS: &[(&str, &str)] = &[
    ("tld/data/latest.json", r#"{"revision":"cli"}"#),
    (
        "tld/data/filters.json",
        r#"[{"name":"upcase"},{"name":"downcase"}]"#,
    ),
    ("tld/data/objects.json", "[]"),
    ("tld/data/tags.json", "[]"),
    ("tld/data/shopify_system_translations.json", "{}"),
    (
        "tld/schemas/manifest_theme.json",
        r#"{"schemas":[{"uri":"theme/x.json","fileMatch":["config/x.json"]}]}"#,
    ),
    (
        "tld/schemas/manifest_theme_app_extension.json",
        r#"{"schemas":[]}"#,
    ),
    (
        "tld/schemas/theme/x.json",
        r#"{"type":"object","properties":{"a":{"type":"number"}}}"#,
    ),
];

/// A fresh directory with the docs and `files`.
fn fixture(case: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cli")
        .join(case);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in DOCS.iter().chain(files) {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

/// `theme-check <args>` in `dir`, with its own docs cache.
fn theme_check(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_theme-check"))
        .args(args)
        .current_dir(dir)
        .env("SHOPIFY_TLD_ROOT", dir.join("tld"))
        .env("HOME", dir.join("home"))
        .env_remove("XDG_CACHE_HOME")
        .output()
        .unwrap()
}

/// A successful run's offenses (as `check severity file start-end`), config and theme, with uris
/// relative to the config's `rootUri`.
fn parse(out: &Output) -> (Vec<String>, Value, Vec<String>) {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout.clone()).unwrap();
    assert!(stdout.ends_with("]\n"), "{stdout}");
    let [offenses, config, theme] = <[Value; 3]>::try_from(
        serde_json::Deserializer::from_str(&stdout)
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .unwrap(),
    )
    .unwrap();
    let root = format!("{}/", config["rootUri"].as_str().unwrap());
    let rel = |uri: &Value| {
        uri.as_str()
            .unwrap()
            .strip_prefix(&root)
            .unwrap()
            .to_string()
    };
    let pos = |p: &Value| format!("{}:{}", p["line"], p["character"]);
    let mut offenses: Vec<_> = offenses
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            let (check, severity) = (o["check"].as_str().unwrap(), &o["severity"]);
            let (start, end) = (pos(&o["start"]), pos(&o["end"]));
            format!("{check} {severity} {} {start}-{end}", rel(&o["uri"]))
        })
        .collect();
    // ponytail: sorted, as Rust groups offenses by check where TS interleaves them.
    offenses.sort();
    let theme = theme.as_array().unwrap().iter().map(rel).collect();
    (offenses, config, theme)
}

fn check_codes(config: &Value) -> Vec<&str> {
    config["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["meta"]["code"].as_str().unwrap())
        .collect()
}

fn failure(out: &Output) -> (Option<i32>, String) {
    assert!(out.stdout.is_empty());
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into(),
    )
}

#[test]
fn checks_a_theme_with_a_config_file() {
    let bad = "{{ 'x' | nope }}";
    let dir = fixture(
        "theme",
        &[
            // Where the search for third-party checks stops. Shopify's own packages aren't any.
            (
                "theme/node_modules/@shopify/theme-check-node/package.json",
                "{}",
            ),
            (
                "theme/.theme-check.yml",
                "extends: ./base.yml\nroot: dist\ncontext: theme\nignore:\n  - snippets/ignored-too.liquid\nUnknownFilter:\n  severity: warning\n",
            ),
            (
                "theme/base.yml",
                "extends: theme-check:recommended\nroot: elsewhere\ncontext: app\nignore:\n  - snippets/ignored.liquid\nParserBlockingScript:\n  enabled: false\n",
            ),
            ("theme/dist/.hidden/h.liquid", bad),
            // In scope everywhere, so b.liquid's `.shared` is too.
            ("theme/dist/assets/a.css", ".shared { color: red; }"),
            ("theme/dist/config/x.json", r#"{"a": "no"}"#),
            ("theme/dist/sections/s.liquid", r#"<div class="shared"></div>"#),
            ("theme/dist/snippets/a.liquid", bad),
            (
                "theme/dist/snippets/b.liquid",
                "{% stylesheet %}.shared { color: blue; }{% endstylesheet %}",
            ),
            ("theme/dist/snippets/ignored.liquid", bad),
            ("theme/dist/snippets/ignored-too.liquid", bad),
            (
                "theme/dist/snippets/script.liquid",
                r#"<script src="https://example.com/x.js"></script>"#,
            ),
            ("theme/extra/e.liquid", bad),
            ("theme/extra/sub/f.liquid", bad),
        ],
    );
    // A linked directory's files are listed, its directories aren't.
    std::os::unix::fs::symlink("../../extra", dir.join("theme/dist/snippets/link")).unwrap();

    let (offenses, config, theme) = parse(&theme_check(&dir, &["theme"]));
    assert_eq!(
        offenses,
        [
            "OrphanedSnippet 1 snippets/a.liquid 0:0-0:1",
            "OrphanedSnippet 1 snippets/b.liquid 0:0-0:1",
            "OrphanedSnippet 1 snippets/script.liquid 0:0-0:1",
            "RemoteAsset 1 snippets/script.liquid 0:8-0:38",
            "UnknownFilter 1 snippets/a.liquid 0:7-0:13",
            "UnknownFilter 1 snippets/link/e.liquid 0:7-0:13",
            "ValidJSON 0 config/x.json 0:6-0:10",
        ]
    );
    assert_eq!(
        theme,
        [
            "config/x.json",
            "sections/s.liquid",
            "snippets/a.liquid",
            "snippets/b.liquid",
            "snippets/link/e.liquid",
            "snippets/script.liquid",
        ]
    );
    assert_eq!(config["context"], "theme");
    assert!(config["rootUri"]
        .as_str()
        .unwrap()
        .ends_with("/cli/theme/theme/dist"));
    assert_eq!(
        config["ignore"],
        json!([
            "node_modules/**",
            "snippets/ignored.liquid",
            "snippets/ignored-too.liquid"
        ])
    );
    assert_eq!(
        config["settings"]["UnknownFilter"],
        json!({ "enabled": true, "severity": 1 })
    );
    let codes = check_codes(&config);
    assert!(codes.contains(&"UnknownFilter") && !codes.contains(&"ParserBlockingScript"));
}

#[test]
fn uses_the_app_config_in_an_app() {
    let dir = fixture(
        "app",
        &[
            // The search for third-party checks stops at the repo, so this isn't one.
            ("app/.git/HEAD", ""),
            ("node_modules/theme-check-extra/package.json", "{}"),
            ("app/shopify.app.toml", ""),
            // The app schemas don't cover it.
            ("app/config/x.json", r#"{"a": "no"}"#),
            ("legacy.yml", "extends: :theme_app_extensions\n"),
        ],
    );
    for args in [&["app"][..], &["app", "legacy.yml"]] {
        let (offenses, config, theme) = parse(&theme_check(&dir, args));
        assert_eq!(offenses, [""; 0], "{args:?}");
        assert_eq!(theme, ["config/x.json"]);
        assert_eq!(config["context"], "app", "{args:?}");
        assert!(
            check_codes(&config).contains(&"AppBlockValidTags"),
            "{args:?}"
        );
    }
}

#[test]
fn fails_on_a_bad_config() {
    let dir = fixture(
        "bad",
        &[
            ("theme/.git/HEAD", ""),
            ("absolute.yml", "root: /theme\n"),
            ("type.yml", "LiquidNestingDepth:\n  maxDepth: '10'\n"),
            ("theme/snippets/a.liquid", ""),
        ],
    );
    let cwd = std::fs::canonicalize(&dir).unwrap();
    assert_eq!(
        failure(&theme_check(&dir, &["theme", "absolute.yml"])),
        (
            Some(1),
            "Error: the \"root\" property can only be relative\n".into()
        )
    );
    assert_eq!(
        failure(&theme_check(&dir, &["theme", "type.yml"])),
        (
            Some(1),
            "AssertionError [ERR_ASSERTION]: Invalid type for setting maxDepth: expected number, got string\n\n'string' !== 'number'\n\n".into()
        )
    );
    assert_eq!(
        failure(&theme_check(&dir, &["theme", "missing.yml"])),
        (
            Some(1),
            format!(
                "Error: ENOENT: no such file or directory, open '{}/missing.yml'\n",
                cwd.display()
            )
        )
    );
    assert_eq!(failure(&theme_check(&dir, &[])).0, Some(2));
}

#[test]
fn autofixes() {
    let dir = fixture(
        "autofix",
        &[
            ("theme/.git/HEAD", ""),
            (
                "theme/snippets/a.liquid",
                "{{ 'hello' | upcase | | downcase }}\n",
            ),
        ],
    );
    let out = theme_check(&dir, &["theme", "--autofix"]);
    assert!(out.status.success() && out.stdout.is_empty(), "{out:?}");
    assert_eq!(
        std::fs::read_to_string(dir.join("theme/snippets/a.liquid")).unwrap(),
        "{{ 'hello' | upcase | downcase }}\n"
    );
}

#[test]
fn checks_deep_files() {
    // Under TS's limit, and deeper than a debug build parses on one default thread's stack.
    let n = 500;
    let deep = "{% if a %}".repeat(n) + &"{% endif %}".repeat(n);
    let dir = fixture(
        "deep",
        &[("theme/.git/HEAD", ""), ("theme/snippets/a.liquid", &deep)],
    );
    let (offenses, _, _) = parse(&theme_check(&dir, &["theme"]));
    let too_deep = offenses
        .iter()
        .filter(|o| o.starts_with("LiquidNestingDepth "));
    assert_eq!(too_deep.count(), n - 10);
    assert_eq!(
        offenses.len(),
        n - 10 + 2,
        "and LiquidComplexity, OrphanedSnippet"
    );
}

#[test]
fn the_library_reports_byte_columns() {
    let dir = fixture(
        "library",
        &[
            ("theme/snippets/a.liquid", "é\n<p>é</p>{{ 'x' | nope }}"),
            ("theme/config/x.json", r#"{"a": "b"}"#),
            ("theme/.hidden/b.liquid", "{{ 'x' | nope }}"),
        ],
    );
    // In this process, so `check` reads the docs fixture into its own cache too.
    std::env::set_var("SHOPIFY_TLD_ROOT", dir.join("tld"));
    std::env::set_var("HOME", dir.join("home"));
    std::env::remove_var("XDG_CACHE_HOME");

    let report = theme_check::check(&dir.join("theme"), None).unwrap();
    let file = dir.join("theme/snippets/a.liquid");
    assert_eq!(
        report.files,
        [dir.join("theme/config/x.json"), file.clone()]
    );
    let o = report
        .offenses
        .iter()
        .find(|o| o.check == "UnknownFilter")
        .unwrap();
    // The binary says 1:15-1:21: UTF-16 columns, where `é` is one unit, not two bytes.
    assert_eq!(
        (&o.path, o.range.clone(), o.start, o.end),
        (
            &file,
            19..25,
            theme_check::Position {
                line: 1,
                column: 16
            },
            theme_check::Position {
                line: 1,
                column: 22
            }
        )
    );

    // A `Checker` reports the same, from the disk with the downloaded docs, or from memory with
    // the docs and schemas it's given.
    let debug = |r: &theme_check::Report| format!("{:?}", (&r.files, &r.offenses));
    let disk = theme_check::Checker::new();
    assert_eq!(
        debug(&disk.run(&theme_check::Disk, dir.join("theme")).unwrap()),
        debug(&report)
    );
    let doc = |p: &str| DOCS.iter().find(|(path, _)| path.ends_with(p)).unwrap().1;
    let fs: theme_check::MemoryFs = std::fs::read_dir(dir.join("theme/snippets"))
        .unwrap()
        .chain(std::fs::read_dir(dir.join("theme/config")).unwrap())
        .chain(std::fs::read_dir(dir.join("theme/.hidden")).unwrap())
        .map(|e| {
            let p = e.unwrap().path();
            (p.clone(), std::fs::read_to_string(p).unwrap())
        })
        .collect();
    let docs = theme_check::Docs::from_json(
        doc("filters.json"),
        doc("objects.json"),
        doc("tags.json"),
        doc("shopify_system_translations.json"),
    )
    .unwrap();
    let schemas = vec![theme_check::Schema {
        uri: "theme-schemas://x.json".into(),
        file_match: vec!["config/x.json".into()],
        json: doc("theme/x.json").into(),
    }];
    let memory = theme_check::Checker::new().docs(docs).schemas(schemas);
    // It's `Sync`, so threads can share one.
    let in_memory = std::thread::scope(|s| {
        s.spawn(|| memory.run(&fs, dir.join("theme")))
            .join()
            .unwrap()
    });
    assert_eq!(debug(&in_memory.unwrap()), debug(&report));
    assert!(report.offenses.iter().any(|o| o.path.ends_with("x.json")));

    // A file or directory that can't be read fails the run, so the theme doesn't look checked.
    use theme_check::FileSystem;
    struct Broken<'a>(&'a theme_check::MemoryFs, &'a str);
    impl FileSystem for Broken<'_> {
        fn read_to_string(&self, path: &Path) -> std::io::Result<String> {
            if path.ends_with(self.1) {
                Err(std::io::Error::other("broken"))
            } else {
                self.0.read_to_string(path)
            }
        }
        fn read_dir(&self, path: &Path) -> std::io::Result<Vec<(PathBuf, bool)>> {
            if path.ends_with(self.1) {
                Err(std::io::Error::other("broken"))
            } else {
                self.0.read_dir(path)
            }
        }
        fn size(&self, path: &Path) -> std::io::Result<u64> {
            self.0.size(path)
        }
    }
    for broken in ["snippets/a.liquid", "config"] {
        let e = memory
            .run(&Broken(&fs, broken), dir.join("theme"))
            .unwrap_err();
        assert!(e.to_string().ends_with(&format!("{broken}: broken")), "{e}");
    }
}

#[test]
fn looks_up_theme_files_only_in_the_theme() {
    // Each name leads from the directory a check looks in to the directory with the theme in it.
    let names = [
        "../../outside",
        "%2e%2e%2f%2e%2e%2foutside",
        "..\\..\\outside",
    ];
    let mut files = vec![
        (
            "theme/.theme-check.yml".to_string(),
            "extends: nothing\nMissingAsset:\n  enabled: true\nValidStaticBlockType:\n  enabled: true\nJSONMissingSection:\n  enabled: true\n".to_string(),
        ),
        // The file system resolves `..` in a directory only when the directory exists.
        ("theme/assets/inside.js".to_string(), String::new()),
        ("theme/blocks/inside.liquid".to_string(), String::new()),
    ];
    for (i, name) in names.iter().enumerate() {
        files.push((
            format!("theme/snippets/asset-{i}.liquid"),
            format!("{{{{ '{name}.js' | asset_url }}}}"),
        ));
        files.push((
            format!("theme/sections/block-{i}.liquid"),
            format!(r#"{{% content_for "block", type: "{name}", id: "static" %}}"#),
        ));
        files.push((
            format!("theme/templates/index-{i}.json"),
            json!({ "sections": { "main": { "type": name } }, "order": ["main"] }).to_string(),
        ));
    }
    let files: Vec<_> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let dir = fixture("outside", &files);

    let (without_outside_files, _, _) = parse(&theme_check(&dir, &["theme"]));
    std::fs::write(dir.join("outside.js"), "outside").unwrap();
    std::fs::write(dir.join("outside.liquid"), "outside").unwrap();
    let (with_outside_files, _, _) = parse(&theme_check(&dir, &["theme"]));

    assert_eq!(with_outside_files, without_outside_files);
    for code in ["JSONMissingSection", "MissingAsset", "ValidStaticBlockType"] {
        let reported = with_outside_files
            .iter()
            .filter(|o| o.starts_with(&format!("{code} ")));
        assert_eq!(
            reported.count(),
            names.len(),
            "{code}: {with_outside_files:?}"
        );
    }
}

#[test]
fn sends_no_request_to_a_loopback_address() {
    use std::io::{BufRead, BufReader, Write};
    // A server on 127.0.0.1 that records the paths it is asked for, and answers each with a large
    // `Content-Length`.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let recorded = requests.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let line = lines.next().and_then(Result::ok).unwrap_or_default();
            while lines
                .next()
                .and_then(Result::ok)
                .is_some_and(|l| !l.is_empty())
            {}
            recorded.lock().unwrap().push(line);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\n");
        }
    });
    let config = "extends: nothing\nAssetSizeCSS:\n  enabled: true\n  thresholdInBytes: 1\nAssetSizeJavaScript:\n  enabled: true\n  thresholdInBytes: 1\n";
    let liquid = format!(
        "<link rel=\"stylesheet\" href=\"http://127.0.0.1:{port}/link.css\">\n\
         {{{{ 'http://127.0.0.1:{port}/tag.css' | stylesheet_tag }}}}\n\
         <script src=\"http://localhost:{port}/script.js\"></script>\n\
         {{{{ 'http://0x7f000001:{port}/tag.js' | script_tag }}}}\n"
    );
    let dir = fixture(
        "loopback",
        &[
            ("theme/.theme-check.yml", config),
            ("theme/snippets/assets.liquid", &liquid),
        ],
    );

    let (offenses, _, _) = parse(&theme_check(&dir, &["theme"]));

    assert_eq!(offenses, Vec::<String>::new());
    assert_eq!(*requests.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn finds_liquid_doc_definitions_wherever_the_theme_is() {
    let theme = |root: &str| {
        [
            (
                format!("{root}/sections/main.liquid"),
                "{% render 'card' %}".to_string(),
            ),
            (
                format!("{root}/snippets/card.liquid"),
                "{% doc %}\n  @param {string} title - The card title\n{% enddoc %}".to_string(),
            ),
        ]
    };
    let missing_arguments = |dir: &Path, root: &str| {
        let (offenses, _, _) = parse(&theme_check(dir, &[root]));
        offenses
            .into_iter()
            .filter(|o| o.starts_with("MissingRenderSnippetArguments "))
            .collect::<Vec<_>>()
    };
    let expected = ["MissingRenderSnippetArguments 1 sections/main.liquid 0:10-0:17"];

    // A space, which the theme's file uris don't encode.
    let files = theme("my theme");
    let files: Vec<_> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let dir = fixture("liquid-doc-space", &files);
    assert_eq!(missing_arguments(&dir, "my theme"), expected);

    // The config's `root`, which the theme's files are relative to.
    let mut files = theme("theme/dist").to_vec();
    files.push(("theme/.theme-check.yml".into(), "root: dist\n".into()));
    let files: Vec<_> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let dir = fixture("liquid-doc-root", &files);
    assert_eq!(missing_arguments(&dir, "theme"), expected);
}

#[test]
fn reports_the_same_orphaned_snippets_with_a_file_in_templates_that_is_not_a_template() {
    let orphaned_snippets = |case: &str, templates: &[(&str, &str)]| {
        let theme = [
            ("theme/layout/theme.liquid", "{{ content_for_layout }}"),
            ("theme/sections/main.liquid", "{% render 'greeting' %}"),
            ("theme/snippets/greeting.liquid", "Hello"),
            ("theme/snippets/orphan.liquid", "Orphan"),
            (
                "theme/templates/index.json",
                r#"{ "sections": { "main": { "type": "main" } }, "order": ["main"] }"#,
            ),
        ];
        let files: Vec<_> = theme.iter().chain(templates).copied().collect();
        let (offenses, _, _) = parse(&theme_check(&fixture(case, &files), &["theme"]));
        offenses
            .into_iter()
            .filter(|o| o.starts_with("OrphanedSnippet "))
            .collect::<Vec<_>>()
    };
    let expected = ["OrphanedSnippet 1 snippets/orphan.liquid 0:0-0:1"];

    assert_eq!(orphaned_snippets("templates", &[]), expected);
    let stray = [
        ("theme/templates/.DS_Store", ""),
        ("theme/templates/customers/.keep", ""),
    ];
    assert_eq!(orphaned_snippets("templates-stray-files", &stray), expected);
}

#[test]
fn reads_and_checks_uppercase_and_mixed_case_extensions() {
    let dir = fixture(
        "case-insensitive-extensions",
        &[
            ("theme/snippets/card.LIQUID", "{% assign = 1 %}"),
            (
                "theme/sections/top-group.JSON",
                r#"{"type": "header", "name": "Top", "sections": {"#,
            ),
            (
                "theme/sections/hero.LIQUID",
                r#"<div>Hello</div>{% schema %}{"name":"Hero","settings":[{"type":"text","id":"heading","label":"Heading"}]}{% endschema %}"#,
            ),
            (
                "theme/templates/index.Json",
                r#"{"sections":{"main":{"type":"missing"}},"order":["main"]}"#,
            ),
            (
                "theme/templates/page.JSON",
                r#"{"sections":{"main":{"type":"hero","settings":{"unknown_key":"x"}}},"order":["main"]}"#,
            ),
            ("theme/config/x.JSON", r#"{"a": "not-a-number"}"#),
        ],
    );
    let (offenses, _, theme) = parse(&theme_check(&dir, &["theme"]));
    let mut theme = theme;
    theme.sort();
    assert_eq!(
        theme,
        [
            "config/x.JSON",
            "sections/hero.LIQUID",
            "sections/top-group.JSON",
            "snippets/card.LIQUID",
            "templates/index.Json",
            "templates/page.JSON",
        ]
    );
    assert!(offenses
        .iter()
        .any(|o| o.starts_with("LiquidSyntaxError 0 snippets/card.LIQUID ")));
    assert!(offenses
        .iter()
        .any(|o| o.starts_with("ValidJSON 0 sections/top-group.JSON ")));
    assert!(offenses
        .iter()
        .any(|o| o.starts_with("JSONMissingSection 0 templates/index.Json ")));
    assert!(offenses
        .iter()
        .any(|o| o.starts_with("ValidSettingsKey 0 templates/page.JSON ")));
    assert!(offenses
        .iter()
        .any(|o| o.starts_with("ValidJSON 0 config/x.JSON ")));
}

#[test]
fn resolves_graph_references_to_uppercase_liquid_snippets() {
    let dir = fixture(
        "uppercase-snippet-graph",
        &[
            ("theme/sections/hero.liquid", "{% render 'card' %}"),
            ("theme/snippets/card.LIQUID", "{% render 'inner' %}"),
            ("theme/snippets/inner.LIQUID", "<p>Inner</p>"),
            ("theme/snippets/unused.LIQUID", "<p>Unused</p>"),
        ],
    );
    let (offenses, _, _) = parse(&theme_check(&dir, &["theme"]));
    let orphans: Vec<&String> = offenses
        .iter()
        .filter(|o| o.starts_with("OrphanedSnippet "))
        .collect();
    assert_eq!(
        orphans,
        ["OrphanedSnippet 1 snippets/unused.LIQUID 0:0-0:1"]
    );
}

#[test]
fn resolves_doc_definitions_for_uppercase_liquid_blocks() {
    let dir = fixture(
        "uppercase-block-doc-def",
        &[(
            "theme/blocks/card.LIQUID",
            concat!(
                "{{ heading }}\n",
                "{{ missing_var }}\n",
                "{% schema %}\n",
                "{\"name\":\"Card\",\"settings\":[{\"type\":\"text\",\"id\":\"heading\",\"label\":\"Heading\"}]}\n",
                "{% endschema %}\n",
            ),
        )],
    );
    let (offenses, _, _) = parse(&theme_check(&dir, &["theme"]));
    let undef: Vec<&String> = offenses
        .iter()
        .filter(|o| o.starts_with("UndefinedObject "))
        .collect();
    assert_eq!(undef, ["UndefinedObject 1 blocks/card.LIQUID 1:3-1:14"]);
}
