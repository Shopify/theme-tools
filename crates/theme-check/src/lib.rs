//! Theme Check, the linter for Shopify themes.
//!
//! ```no_run
//! let report = theme_check::check("path/to/theme".as_ref(), None)?;
//! for offense in &report.offenses {
//!     let line = offense.start.line + 1;
//!     println!("{}:{line} {}: {}", offense.path.display(), offense.check, offense.message);
//! }
//! # Ok::<(), theme_check::Error>(())
//! ```
//!
//! Or with the files, docs, schemas and checks you give it:
//!
//! ```
//! use theme_check::{Checker, Docs, MemoryFs};
//!
//! let fs: MemoryFs = [("/theme/snippets/a.liquid", "{{ 'x' | nope }}")]
//!     .into_iter()
//!     .collect();
//! let docs = Docs::from_json(r#"[{"name": "upcase"}]"#, "[]", "[]", "{}")?;
//! let report = Checker::new()
//!     .docs(docs)
//!     .schemas(Vec::new())
//!     .checks(theme_check::checks().filter(|c| c.code == "UnknownFilter"))
//!     .run(&fs, "/theme")?;
//! assert_eq!(report.offenses[0].message, "Unknown filter 'nope' used.");
//! # Ok::<(), theme_check::Error>(())
//! ```
//!
//! Checks of your own walk the [`ast`]:
//!
//! ```
//! use theme_check::ast::{NodeKind, NodeRef};
//! use theme_check::{Check, CheckResult, Checker, Context, Create, Docs, LiquidCheck, MemoryFs};
//!
//! struct NoInclude;
//!
//! impl<'a> LiquidCheck<'a> for NoInclude {
//!     fn kinds(&self) -> &'static [NodeKind] {
//!         &[NodeKind::LiquidTag]
//!     }
//!     fn enter(&mut self, node: NodeRef<'a>, _: &[NodeRef<'a>], cx: &mut Context<'a>) -> CheckResult {
//!         if let NodeRef::LiquidTag(tag) = node {
//!             if tag.name == "include" {
//!                 cx.report("Use render, not include.", tag.span);
//!             }
//!         }
//!         Ok(())
//!     }
//! }
//!
//! static NO_INCLUDE: Check = Check {
//!     code: "NoInclude",
//!     name: "Use render, not include",
//!     aliases: &[],
//!     severity: theme_check::Severity::Warning,
//!     recommended: false,
//!     deprecated: false,
//!     schema: &[],
//!     create: Create::Liquid(|_| Some(Box::new(NoInclude))),
//! };
//!
//! let fs: MemoryFs = [("/theme/snippets/a.liquid", "{% include 'b' %}")]
//!     .into_iter()
//!     .collect();
//! let report = Checker::new()
//!     .docs(Docs::from_json("[]", "[]", "[]", "{}")?)
//!     .schemas(Vec::new())
//!     .checks([&NO_INCLUDE])
//!     .run(&fs, "/theme")?;
//! assert_eq!(report.offenses[0].message, "Use render, not include.");
//! # Ok::<(), theme_check::Error>(())
//! ```

// The port's internals, for the CLI and the specs. They aren't part of the API.
#[doc(hidden)]
pub mod block_parameters;
mod cache;
#[doc(hidden)]
pub mod checks;
#[doc(hidden)]
pub mod context;
#[doc(hidden)]
pub mod docs;
#[doc(hidden)]
pub mod docset;
#[doc(hidden)]
pub mod fixes;
mod fs;
#[doc(hidden)]
pub mod graph;
#[doc(hidden)]
pub mod js;
#[doc(hidden)]
pub mod json;
#[doc(hidden)]
pub mod json_validator;
#[doc(hidden)]
pub mod liquid_doc;
#[doc(hidden)]
pub mod minimatch;
#[doc(hidden)]
pub mod node;
#[doc(hidden)]
pub mod path;
#[doc(hidden)]
pub mod runner;
#[doc(hidden)]
pub mod schema;
#[doc(hidden)]
pub mod source;
#[doc(hidden)]
pub mod visible_if;
#[doc(hidden)]
pub mod visitor;
#[doc(hidden)]
pub mod yaml;

pub use context::{
    CheckDef as Check, CheckError, CheckResult, Context, Create, LiquidCheck, Mode, Severity,
};
pub use docs::Schema;
pub use fs::{Disk, FileSystem, MemoryFs};
pub use liquid_ast as ast;

use cache::Cache;
use context::Config;
use serde_json::{Map, Value};
use source::SourceCode;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::ops::Range;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// What a run found.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Report {
    /// In file order.
    pub offenses: Vec<Offense>,
    /// The files that were checked: every file of the theme, or the named files of
    /// [`Checker::run_files`] that are in it.
    pub files: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Offense {
    /// The check's name, like `UnknownFilter`.
    pub check: &'static str,
    pub path: PathBuf,
    pub message: String,
    pub severity: Severity,
    /// Byte offsets in the file.
    pub range: Range<usize>,
    pub start: Position,
    pub end: Position,
}

/// A place in a file: a 0-based line, and a byte offset in that line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// Why a run failed, like a config that can't be read, or a [`Checker::cancelable`] run that was
/// cancelled.
#[derive(Clone, Debug)]
pub struct Error {
    message: String,
    cancelled: bool,
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Error {
            message: message.into(),
            cancelled: false,
        }
    }

    fn cancelled() -> Self {
        Error {
            message: "cancelled".into(),
            cancelled: true,
        }
    }

    /// Whether the run was cancelled, rather than failed.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<node::JsError> for Error {
    fn from(e: node::JsError) -> Self {
        Error::new(e.message)
    }
}

/// Checks the theme at `root` on disk. The config is `config`, else the theme's
/// `.theme-check.yml`, else the recommended checks. A [`Checker`] takes files, docs, schemas and
/// checks of your own.
pub fn check(root: &Path, config: Option<&Path>) -> Result<Report, Error> {
    let config = config.map(resolve);
    let (_, report) = node::run(&resolve(root), config.as_deref(), Box::new(|_| {}), report)?;
    Ok(report)
}

/// Checks the theme at `root` like [`check`], and writes the fixes that are safe to apply.
pub fn fix(root: &Path, config: Option<&Path>) -> Result<(), Error> {
    let config = config.map(resolve);
    Ok(node::check_and_autofix(&resolve(root), config.as_deref())?)
}

/// `path` from `root`, with `.` and `..` resolved by the platform's path components: on Windows,
/// `/` and `\` both separate them and `C:` names a drive, and on Unix, `\` is part of a name.
fn lexical_path(root: &Path, path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in root.join(path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            component => out.push(component),
        }
    }
    out
}

/// `path` made absolute, as the CLI does.
fn resolve(path: &Path) -> String {
    let cwd = std::env::current_dir()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "/".into());
    node::posix_resolve(&cwd, &path.to_string_lossy())
}

fn report(theme: &[&SourceCode], offenses: &[context::Offense]) -> Report {
    let files: HashMap<&str, &SourceCode> = theme.iter().map(|f| (f.uri.as_str(), *f)).collect();
    let offenses = offenses
        .iter()
        .map(|o| {
            let file = files.get(o.uri.as_str());
            let at = |byte, fallback: source::Position| {
                let (line, column) = file
                    .map_or((fallback.line as usize, fallback.character as usize), |f| {
                        f.line_column(byte)
                    });
                Position { line, column }
            };
            Offense {
                check: o.check,
                path: path::fs_path(&o.uri).into(),
                message: o.message.clone(),
                severity: o.severity,
                range: o.start_byte..o.end_byte,
                start: at(o.start_byte, o.start),
                end: at(o.end_byte, o.end),
            }
        })
        .collect();
    Report {
        offenses,
        files: theme.iter().map(|f| path::fs_path(&f.uri).into()).collect(),
    }
}

/// The checks that come with Theme Check.
pub fn checks() -> impl Iterator<Item = &'static Check> {
    checks::ALL_CHECKS.iter().copied()
}

/// What checks like `UnknownFilter` check Liquid against: theme-liquid-docs' filters, objects,
/// tags and translations.
pub struct Docs(docset::ThemeDocset);

impl Docs {
    /// The docs from the text of theme-liquid-docs' `filters.json`, `objects.json`, `tags.json`
    /// and `shopify_system_translations.json`.
    pub fn from_json(
        filters: &str,
        objects: &str,
        tags: &str,
        system_translations: &str,
    ) -> Result<Self, Error> {
        let parse = |name: &str, json: &str| {
            serde_json::from_str::<Value>(json).map_err(|e| Error::new(format!("{name}: {e}")))
        };
        let list = |name: &str, json: &str| match parse(name, json)? {
            Value::Array(a) => Ok(a),
            _ => Err(Error::new(format!("{name}: not an array"))),
        };
        let Value::Object(translations) = parse("system_translations", system_translations)? else {
            return Err(Error::new("system_translations: not an object"));
        };
        Ok(Docs(docset::ThemeDocset::augmented(
            list("filters", filters)?,
            list("objects", objects)?,
            list("tags", tags)?,
            translations,
        )))
    }
}

/// Checks themes with the docs, schemas and checks you give it. Make one and run it on every
/// theme: it's `Sync`, so threads can share it.
///
/// By default, it runs the recommended checks, with the docs and schemas downloaded from
/// theme-liquid-docs (and cached). A theme's `.theme-check.yml` is only read by [`check`].
pub struct Checker {
    docs: Option<Docs>,
    schemas: Option<Vec<Schema>>,
    checks: Option<Vec<&'static Check>>,
    settings: Map<String, Value>,
    ignore: Vec<String>,
    threads: usize,
    mode: Mode,
    downloaded: docs::ThemeLiquidDocsManager,
    cache: Arc<Cache>,
}

impl Default for Checker {
    fn default() -> Self {
        Self::new()
    }
}

impl Checker {
    pub fn new() -> Self {
        Checker {
            docs: None,
            schemas: None,
            checks: None,
            settings: Map::new(),
            ignore: Vec::new(),
            threads: 0,
            mode: Mode::Theme,
            downloaded: docs::ThemeLiquidDocsManager::new(Box::new(|_| {})),
            cache: Arc::new(Cache::new(0)),
        }
    }

    /// The docs to check against, instead of downloading them.
    pub fn docs(mut self, docs: Docs) -> Self {
        self.docs = Some(docs);
        self
    }

    /// The schemas that JSON is validated with, instead of downloading them. The work that
    /// [`Self::cache`] kept is dropped, because its validations used the old schemas.
    pub fn schemas(mut self, schemas: Vec<Schema>) -> Self {
        self.schemas = Some(schemas);
        self.cache = Arc::new(Cache::new(self.cache.budget()));
        self
    }

    /// The checks to run, like [`checks`] and your own, instead of the recommended ones.
    pub fn checks(mut self, checks: impl IntoIterator<Item = &'static Check>) -> Self {
        self.checks = Some(checks.into_iter().collect());
        self
    }

    /// The checks' settings, by name, as in `.theme-check.yml`:
    /// `{"AssetSizeCSS": {"severity": "error", "threshold_in_bytes": 50000}}`. Without
    /// [`Self::checks`], they're merged into the recommended config, so a check with settings
    /// runs unless they say `"enabled": false`. With them, `"enabled": false` turns one off.
    pub fn settings(mut self, settings: Map<String, Value>) -> Self {
        self.settings = settings;
        self
    }

    /// The files to leave out, as in `.theme-check.yml`'s `ignore`: `_drafts/**` leaves out every
    /// `_drafts` folder, and a pattern that starts with `/` is from the root. They aren't read or
    /// checked, so lookups like block schemas don't find them.
    ///
    /// ```
    /// # use theme_check::{Checker, Docs, MemoryFs};
    /// let fs: MemoryFs = [
    ///     ("/theme/blocks/a.liquid", "{{ 'x' | nope }}"),
    ///     ("/theme/blocks/_drafts/a.liquid", "{{ 'x' | nope }}"),
    /// ]
    /// .into_iter()
    /// .collect();
    /// let report = Checker::new()
    /// #   .docs(Docs::from_json("[]", "[]", "[]", "{}")?)
    /// #   .schemas(Vec::new())
    ///     .ignore(["_drafts/**"])
    ///     .run(&fs, "/theme")?;
    /// assert_eq!(report.files, [std::path::PathBuf::from("/theme/blocks/a.liquid")]);
    /// # Ok::<(), theme_check::Error>(())
    /// ```
    pub fn ignore(mut self, patterns: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ignore = patterns.into_iter().map(Into::into).collect();
        self
    }

    /// How many threads check the files. 0, the default, is one per core. With 1, they're checked
    /// on the calling thread. A check that panics panics on the calling thread either way.
    pub fn threads(mut self, threads: usize) -> Self {
        self.threads = threads;
        self
    }

    /// Whether `root` is a theme, the default, or a theme app extension, as `.theme-check.yml`'s
    /// `context` says. It decides how the checks read the files: with [`Mode::App`], a file in
    /// `blocks` is an app block, whose schema isn't a theme block's, and a snippet sees the objects
    /// of the block that renders it. Without [`Self::schemas`], it also decides the schemas that
    /// are downloaded. The work that [`Self::cache`] kept is dropped, because its validations may
    /// have used other schemas.
    ///
    /// ```
    /// # use theme_check::{Checker, Docs, MemoryFs, Mode};
    /// let extension: MemoryFs = [("/extension/blocks/app.liquid", "{{ block.id }}")]
    ///     .into_iter()
    ///     .collect();
    /// let report = Checker::new()
    /// #   .docs(Docs::from_json("[]", "[]", "[]", "{}")?)
    /// #   .schemas(Vec::new())
    ///     .mode(Mode::App)
    ///     .run(&extension, "/extension")?;
    /// assert_eq!(report.files, [std::path::PathBuf::from("/extension/blocks/app.liquid")]);
    /// # Ok::<(), theme_check::Error>(())
    /// ```
    pub fn mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self.cache = Arc::new(Cache::new(self.cache.budget()));
        self
    }

    /// How much work the checker keeps between runs, in bytes of the files' text. A run reads
    /// every file, and it reuses the parse and the JSON validation of each file whose path and
    /// text are the same as in an earlier run, so a theme is checked again faster after a few of
    /// its files change. The work that was used the least recently goes first.
    ///
    /// 0, the default, keeps nothing. The parse of a file takes about 10 to 40 times as much memory
    /// as its text.
    ///
    /// ```
    /// # use theme_check::{Checker, Docs, MemoryFs};
    /// let checker = Checker::new()
    /// #   .docs(Docs::from_json("[]", "[]", "[]", "{}")?)
    /// #   .schemas(Vec::new())
    ///     .cache(64 << 20);
    /// let theme: MemoryFs = [("/theme/snippets/a.liquid", "{{ 'x' | nope }}")]
    ///     .into_iter()
    ///     .collect();
    /// let first = checker.run(&theme, "/theme")?;
    /// // The second run parses nothing: the text of the theme is the same.
    /// let second = checker.run(&theme, "/theme")?;
    /// assert_eq!(first.offenses.len(), second.offenses.len());
    /// # Ok::<(), theme_check::Error>(())
    /// ```
    pub fn cache(mut self, bytes: usize) -> Self {
        self.cache = Arc::new(Cache::new(bytes));
        self
    }

    /// Checks the theme at `root` in `fs`: its `.liquid` and `.json` files, but not dot files,
    /// `node_modules`, which the recommended config ignores, or [`Self::ignore`]'s. It fails if
    /// `root` or a directory below it can't be listed, or a file can't be read.
    pub fn run(&self, fs: &dyn FileSystem, root: impl AsRef<Path>) -> Result<Report, Error> {
        self.cancelable(&|| false).run(fs, root)
    }

    /// Checks only `files` of the theme at `root` in `fs`, for a run that needs the offenses of a
    /// few files, like the ones being edited. It reads every file that [`Self::run`] reads, so
    /// the checks that look at other files still find them: the locales, the snippets that a file
    /// renders, the blocks of a section and the theme graph. A file has the offenses that
    /// [`Self::run`] reports for it, in the same order.
    ///
    /// A relative path in `files` is from `root`. A path that isn't one of the files that
    /// [`Self::run`] checks, such as an ignored file, isn't checked: [`Report::files`] lists the
    /// files that were.
    ///
    /// ```
    /// # use theme_check::{Checker, Docs, MemoryFs};
    /// let fs: MemoryFs = [
    ///     ("/theme/snippets/card.liquid", "{% doc %} @param {string} [title] {% enddoc %}{{ 'x' | nope }}"),
    ///     ("/theme/snippets/page.liquid", "{% render 'card', heading: 'Hi' %}"),
    /// ]
    /// .into_iter()
    /// .collect();
    /// let checker = Checker::new()
    /// #   .docs(Docs::from_json("[]", "[]", "[]", "{}")?)
    /// #   .schemas(Vec::new())
    ///     .checks(theme_check::checks().filter(|c| {
    ///         ["UnknownFilter", "UnrecognizedRenderSnippetArguments"].contains(&c.code)
    ///     }));
    /// let report = checker.run_files(&fs, "/theme", ["snippets/page.liquid"])?;
    /// assert_eq!(report.files, [std::path::PathBuf::from("/theme/snippets/page.liquid")]);
    /// // card.liquid isn't checked, but its doc still says that `title` is its only parameter.
    /// let checks: Vec<_> = report.offenses.iter().map(|o| o.check).collect();
    /// assert_eq!(checks, ["UnrecognizedRenderSnippetArguments"]);
    /// # Ok::<(), theme_check::Error>(())
    /// ```
    pub fn run_files(
        &self,
        fs: &dyn FileSystem,
        root: impl AsRef<Path>,
        files: impl IntoIterator<Item = impl AsRef<Path>>,
    ) -> Result<Report, Error> {
        self.cancelable(&|| false).run_files(fs, root, files)
    }

    /// This checker, for a run that stops when `cancelled` returns true. It's called before each
    /// file is read, parsed and checked, and before the theme graph is built, from the threads
    /// that do it.
    ///
    /// ```
    /// # use theme_check::{Checker, Docs, MemoryFs};
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// # let fs: MemoryFs = [("/theme/snippets/a.liquid", "")].into_iter().collect();
    /// # let checker = Checker::new().docs(Docs::from_json("[]", "[]", "[]", "{}")?);
    /// # let checker = checker.schemas(Vec::new());
    /// let stop = AtomicBool::new(true);
    /// let result = checker.cancelable(&|| stop.load(Ordering::Relaxed)).run(&fs, "/theme");
    /// assert!(result.is_err_and(|e| e.is_cancelled()));
    /// # Ok::<(), theme_check::Error>(())
    /// ```
    pub fn cancelable<'a>(&'a self, cancelled: &'a (dyn Fn() -> bool + Sync)) -> Cancelable<'a> {
        Cancelable {
            checker: self,
            cancelled,
        }
    }
}

/// A [`Checker`] whose run can be cancelled, from [`Checker::cancelable`].
pub struct Cancelable<'a> {
    checker: &'a Checker,
    cancelled: &'a (dyn Fn() -> bool + Sync),
}

impl Cancelable<'_> {
    /// [`Checker::run`], or an error whose [`Error::is_cancelled`] is true if it was cancelled.
    pub fn run(&self, fs: &dyn FileSystem, root: impl AsRef<Path>) -> Result<Report, Error> {
        self.check(fs, root.as_ref(), None)
    }

    /// [`Checker::run_files`], or an error whose [`Error::is_cancelled`] is true if it was
    /// cancelled.
    pub fn run_files(
        &self,
        fs: &dyn FileSystem,
        root: impl AsRef<Path>,
        files: impl IntoIterator<Item = impl AsRef<Path>>,
    ) -> Result<Report, Error> {
        let files: Vec<PathBuf> = files
            .into_iter()
            .map(|f| f.as_ref().to_path_buf())
            .collect();
        self.check(fs, root.as_ref(), Some(&files))
    }

    /// Checks every file of the theme at `root`, or only `files`.
    fn check(
        &self,
        fs: &dyn FileSystem,
        root: &Path,
        files: Option<&[PathBuf]>,
    ) -> Result<Report, Error> {
        let Cancelable { checker, cancelled } = *self;
        let stop = || {
            if cancelled() {
                Err(Error::cancelled())
            } else {
                Ok(())
            }
        };
        let root = resolve(root);
        let root_uri = path::file_uri(&root);
        let settings = node::config::resolve_check_settings(checker.settings.clone())?;
        let recommended = node::config::recommended_with(settings.clone())?;
        let mut config = match &checker.checks {
            None => recommended,
            Some(checks) => {
                let enabled = |c: &&Check| {
                    settings
                        .get(c.code)
                        .and_then(|s| s.get("enabled"))
                        .is_none_or(json::truthy)
                };
                Config::new(
                    checks.iter().copied().filter(enabled).collect(),
                    settings,
                    recommended.ignore,
                )
            }
        };
        config.ignore.extend(checker.ignore.iter().cloned());

        let mut paths = Vec::new();
        fs::theme_files(fs, Path::new(&root), &mut paths).map_err(|e| Error::new(e.to_string()))?;
        let ignores = runner::ignore_patterns(&config, None, &root_uri);
        let mut paths: Vec<String> = paths
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|p| !ignores.iter().any(|m| m.matches(p)))
            .collect();
        paths.sort_by(|a, b| node::locale_compare(a, b));
        // The indices in `paths` of the files to check.
        let checked: Option<Vec<usize>> = files.map(|files| {
            let root = Path::new(&root);
            let named: HashSet<PathBuf> = files.iter().map(|f| lexical_path(root, f)).collect();
            (0..paths.len())
                .filter(|&i| named.contains(&lexical_path(root, Path::new(&paths[i]))))
                .collect()
        });
        let files = paths
            .iter()
            .map(|p| {
                stop()?;
                match fs.read_to_string(p.as_ref()) {
                    Ok(source) => Ok((path::file_uri(p), source)),
                    Err(e) => Err(Error::new(format!("{p}: {e}"))),
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let parsed = files
            .into_iter()
            .map(|(u, s)| stop().map(|()| checker.cache.parse(&u, s)))
            .collect::<Result<Vec<_>, _>>()?;
        let theme: Vec<&SourceCode> = parsed.iter().map(|f| f.source_code()).collect();
        let schemas = match &checker.schemas {
            Some(schemas) => schemas,
            None => checker.downloaded.schemas(checker.mode),
        };
        let docset = match &checker.docs {
            Some(docs) => &docs.0,
            None => checker.downloaded.docset(),
        };
        let offenses = node::check_theme(
            &config,
            &theme,
            checked.as_deref(),
            &root_uri,
            checker.mode,
            &fs::Uris(fs),
            docset,
            schemas,
            Some(&checker.cache),
            checker.threads,
            cancelled,
        )
        .ok_or_else(Error::cancelled)?;
        let mut report = report(&theme, &offenses);
        if let Some(checked) = checked {
            report.files = checked
                .into_iter()
                .map(|i| std::mem::take(&mut report.files[i]))
                .collect();
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    use std::thread::ThreadId;

    static THREADS: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());
    static COUNTED: AtomicUsize = AtomicUsize::new(0);

    struct RecordThread;

    impl<'a> LiquidCheck<'a> for RecordThread {
        fn start(&mut self, _: &mut Context<'a>) -> CheckResult {
            THREADS.lock().unwrap().push(std::thread::current().id());
            Ok(())
        }
    }

    struct Count;

    impl<'a> LiquidCheck<'a> for Count {
        fn start(&mut self, _: &mut Context<'a>) -> CheckResult {
            COUNTED.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    }

    static CHECKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    struct RecordFile;

    impl<'a> LiquidCheck<'a> for RecordFile {
        fn start(&mut self, cx: &mut Context<'a>) -> CheckResult {
            CHECKED.lock().unwrap().push(cx.file.uri.clone());
            Ok(())
        }
    }

    struct Panic;

    impl<'a> LiquidCheck<'a> for Panic {
        fn start(&mut self, _: &mut Context<'a>) -> CheckResult {
            panic!("boom")
        }
    }

    const fn check(code: &'static str, create: Create) -> Check {
        Check {
            code,
            name: code,
            aliases: &[],
            severity: Severity::Error,
            recommended: false,
            deprecated: false,
            schema: &[],
            create,
        }
    }

    static RECORD_THREAD: Check = check(
        "RecordThread",
        Create::Liquid(|_| Some(Box::new(RecordThread))),
    );
    static COUNT: Check = check("Count", Create::Liquid(|_| Some(Box::new(Count))));
    static PANIC: Check = check("Panic", Create::Liquid(|_| Some(Box::new(Panic))));
    static RECORD_FILE: Check = check("RecordFile", Create::Liquid(|_| Some(Box::new(RecordFile))));

    fn checker(check: &'static Check) -> Checker {
        Checker::new()
            .docs(Docs::from_json("[]", "[]", "[]", "{}").unwrap())
            .schemas(Vec::new())
            .checks([check])
    }

    fn theme() -> MemoryFs {
        [
            ("/theme/snippets/a.liquid", ""),
            ("/theme/snippets/b.liquid", ""),
        ]
        .into_iter()
        .collect()
    }

    #[test]
    fn one_thread_is_the_calling_thread() {
        checker(&RECORD_THREAD)
            .threads(1)
            .run(&theme(), "/theme")
            .unwrap();
        assert_eq!(*THREADS.lock().unwrap(), [std::thread::current().id(); 2]);
    }

    #[test]
    fn a_panic_is_resumed_with_its_message() {
        for threads in [0, 1, 2] {
            let checker = checker(&PANIC).threads(threads);
            let fs = theme();
            let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                checker.run(&fs, "/theme")
            }))
            .unwrap_err();
            assert_eq!(e.downcast_ref::<&str>(), Some(&"boom"), "{threads} threads");
        }
    }

    #[test]
    fn a_run_cancelled_between_files_is_cancelled() {
        let checker = checker(&COUNT).threads(1);
        let e = checker
            .cancelable(&|| COUNTED.load(Ordering::Relaxed) > 0)
            .run(&theme(), "/theme")
            .unwrap_err();
        assert!(e.is_cancelled());
        assert_eq!(COUNTED.load(Ordering::Relaxed), 1);
    }

    static MODES: Mutex<Vec<Mode>> = Mutex::new(Vec::new());

    /// Records the mode that each file is checked in.
    struct RecordMode;

    impl<'a> LiquidCheck<'a> for RecordMode {
        fn start(&mut self, cx: &mut Context<'a>) -> CheckResult {
            MODES.lock().unwrap().push(cx.mode());
            Ok(())
        }
    }

    static RECORD_MODE: Check = check("RecordMode", Create::Liquid(|_| Some(Box::new(RecordMode))));

    #[test]
    fn the_checks_read_the_files_in_the_mode_of_the_checker() {
        let modes_of_run = |checker: Checker| {
            MODES.lock().unwrap().clear();
            checker.threads(1).run(&theme(), "/theme").unwrap();
            std::mem::take(&mut *MODES.lock().unwrap())
        };
        assert_eq!(modes_of_run(checker(&RECORD_MODE)), [Mode::Theme; 2]);
        assert_eq!(
            modes_of_run(checker(&RECORD_MODE).mode(Mode::App)),
            [Mode::App; 2]
        );
    }

    static SOURCES: Mutex<Vec<(PathBuf, usize)>> = Mutex::new(Vec::new());

    /// Records where the text of each file that it checks is.
    struct RecordSource;

    impl<'a> LiquidCheck<'a> for RecordSource {
        fn start(&mut self, cx: &mut Context<'a>) -> CheckResult {
            let at = cx.source().as_ptr() as usize;
            SOURCES.lock().unwrap().push((cx.path(), at));
            Ok(())
        }
    }

    static RECORD_SOURCE: Check = check(
        "RecordSource",
        Create::Liquid(|_| Some(Box::new(RecordSource))),
    );

    fn sources_of_run(checker: &Checker, fs: &MemoryFs) -> HashMap<PathBuf, usize> {
        SOURCES.lock().unwrap().clear();
        checker.run(fs, "/theme").unwrap();
        SOURCES.lock().unwrap().drain(..).collect()
    }

    #[test]
    fn a_kept_file_is_not_parsed_again() {
        let checker = checker(&RECORD_SOURCE).threads(1).cache(1 << 20);
        let first = sources_of_run(&checker, &theme());
        let edited: MemoryFs = [
            ("/theme/snippets/a.liquid", ""),
            ("/theme/snippets/b.liquid", "{{ b }}"),
        ]
        .into_iter()
        .collect();
        let second = sources_of_run(&checker, &edited);
        let (a, b) = (
            Path::new("/theme/snippets/a.liquid"),
            Path::new("/theme/snippets/b.liquid"),
        );
        assert_eq!(second[a], first[a], "the unchanged file's parse is reused");
        assert_ne!(second[b], first[b], "the changed file is parsed again");
        let third = sources_of_run(&checker, &theme());
        assert_eq!(third[b], first[b], "the file's first text is still kept");
    }

    const SECTION_SCHEMA: &str = r#"{
        "type": "object",
        "properties": { "name": { "type": "string" } },
        "required": ["name"]
    }"#;

    const LOCALE_SCHEMA: &str = r#"{
        "type": "object",
        "additionalProperties": { "type": ["string", "object"] }
    }"#;

    fn schemas(section: &str) -> Vec<Schema> {
        let schema = |uri: &str, file_match: &str, json: &str| Schema {
            uri: uri.into(),
            file_match: vec![file_match.into()],
            json: json.into(),
        };
        vec![
            schema("https://x/section.json", "sections/*.liquid", section),
            schema("https://x/locale.json", "locales/*.json", LOCALE_SCHEMA),
        ]
    }

    fn section(schema: &str) -> String {
        format!(
            "<div>{{{{ section.settings.title }}}}</div>\n{{% schema %}}{schema}{{% endschema %}}"
        )
    }

    fn files(section_schema: &str, locale: &str) -> MemoryFs {
        [
            (
                "/theme/sections/a.liquid".to_string(),
                section(section_schema),
            ),
            (
                "/theme/sections/b.liquid".to_string(),
                section(r#"{ "name": "B" }"#),
            ),
            (
                "/theme/locales/en.default.json".to_string(),
                r#"{ "a": "A", "b": { "c": "C" } }"#.into(),
            ),
            ("/theme/locales/fr.json".to_string(), locale.into()),
            (
                "/theme/templates/index.json".to_string(),
                r#"{ "sections": {}, "order": [] }"#.into(),
            ),
        ]
        .into_iter()
        .collect()
    }

    fn offenses(report: &Report) -> Vec<String> {
        report.offenses.iter().map(|o| format!("{o:?}")).collect()
    }

    fn with_schemas(checker: Checker, section: &str) -> Checker {
        checker
            .docs(Docs::from_json("[]", "[]", "[]", "{}").unwrap())
            .schemas(schemas(section))
            .threads(1)
    }

    #[test]
    fn a_kept_run_reports_what_a_new_checker_reports() {
        let kept = with_schemas(Checker::new().cache(1 << 20), SECTION_SCHEMA);
        let edits = [
            (r#"{ "name": "A" }"#, r#"{ "a": "A", "b": { "c": "C" } }"#),
            (r#"{ "name": 1 }"#, r#"{ "a": "A", "b": { "c": "C" } }"#),
            (r#"{ "name": 1 }"#, r#"{ "a": 1, "d": "D" }"#),
            (r#"{ "name": "A" }"#, r#"{ "a": "A", "b": { "c": "C" } }"#),
            (r#"{ "name": 1 }"#, r#"{ "a": 1, "d": "D" }"#),
            (r#"{ "name": "A", }"#, r#"{ "a": "A" "#),
        ];
        let mut reported = HashSet::new();
        for (step, (section_schema, locale)) in edits.into_iter().enumerate() {
            let fs = files(section_schema, locale);
            let new = with_schemas(Checker::new(), SECTION_SCHEMA);
            let expected = offenses(&new.run(&fs, "/theme").unwrap());
            assert_eq!(
                offenses(&kept.run(&fs, "/theme").unwrap()),
                expected,
                "step {step}"
            );
            reported.extend(expected);
        }
        assert!(
            reported.len() > 3,
            "the edits change what is reported: {reported:?}"
        );
    }

    #[test]
    fn new_schemas_drop_the_kept_validations() {
        let fs = files(r#"{ "name": 1 }"#, "{}");
        let kept = with_schemas(Checker::new().cache(1 << 20), SECTION_SCHEMA);
        let strict = offenses(&kept.run(&fs, "/theme").unwrap());
        let kept = kept.schemas(schemas("{}"));
        let new = with_schemas(Checker::new(), "{}");
        let expected = offenses(&new.run(&fs, "/theme").unwrap());
        assert_ne!(strict, expected, "the schemas change what is reported");
        assert_eq!(offenses(&kept.run(&fs, "/theme").unwrap()), expected);
    }

    #[test]
    fn threads_share_a_checker() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<Checker>();
    }

    /// A theme whose offenses need other files: a snippet's doc, the default locales, the blocks
    /// of a section and the theme graph.
    fn linked_theme() -> MemoryFs {
        [
            (
                "/theme/snippets/card.liquid",
                "{% doc %} @param {string} title {% enddoc %}{{ title | nope }}{{ heading }}",
            ),
            (
                "/theme/snippets/page.liquid",
                "{% render 'card', heading: 'Hi' %}{{ 'hello' | t }}{{ 'gone' | t }}",
            ),
            ("/theme/snippets/orphan.liquid", "{{ 'x' | nope }}"),
            (
                "/theme/sections/main.liquid",
                r#"{% render 'page' %}{% content_for 'blocks' %}
{% schema %}{"name": "t:names.main", "settings": [{"type": "text", "id": "s", "label": "t:names.gone"}],
"blocks": [{"type": "tile"}, {"type": "missing"}]}{% endschema %}"#,
            ),
            (
                "/theme/blocks/tile.liquid",
                r#"{% schema %}{"name": "Tile", "settings": [{"type": "text", "id": "a"}, {"type": "text", "id": "a"}]}{% endschema %}"#,
            ),
            ("/theme/layout/theme.liquid", "{{ content_for_header }}{{ content_for_layout }}"),
            ("/theme/templates/index.json", r#"{"sections": {"m": {"type": "main"}}, "order": ["m"]}"#),
            ("/theme/locales/en.default.json", r#"{"hello": "Hi", "bye": "Bye"}"#),
            ("/theme/locales/en.default.schema.json", r#"{"names": {"main": "Main"}}"#),
            ("/theme/locales/fr.json", r#"{"bye": "Salut"}"#),
        ]
        .into_iter()
        .collect()
    }

    fn recommended() -> Checker {
        Checker::new()
            .docs(Docs::from_json(r#"[{"name": "t"}]"#, "[]", "[]", "{}").unwrap())
            .schemas(Vec::new())
    }

    /// `(check, path, start)` of each offense, in order.
    fn located(report: &Report) -> Vec<(&'static str, PathBuf, Position)> {
        report
            .offenses
            .iter()
            .map(|o| (o.check, o.path.clone(), o.start))
            .collect()
    }

    #[test]
    fn named_files_have_the_offenses_of_a_full_run_in_order() {
        let fs = linked_theme();
        for threads in [1, 3] {
            let checker = recommended().threads(threads);
            let full = checker.run(&fs, "/theme").unwrap();
            let page = |p: &str| full.offenses.iter().any(|o| o.path == Path::new(p));
            assert!(
                page("/theme/snippets/page.liquid") && page("/theme/locales/fr.json"),
                "the theme needs offenses that other files cause: {:?}",
                located(&full)
            );
            let n = full.files.len();
            let selections: Vec<Vec<usize>> = (0..n)
                .map(|i| vec![i])
                .chain([(0..n).step_by(2).collect(), (1..n).step_by(2).collect()])
                .chain([(0..n).rev().collect()])
                .collect();
            for selection in selections {
                let named: Vec<&PathBuf> = selection.iter().map(|&i| &full.files[i]).collect();
                let report = checker.run_files(&fs, "/theme", &named).unwrap();
                let mut files = named.clone();
                files.sort_by_key(|f| full.files.iter().position(|g| g == *f));
                assert_eq!(report.files.iter().collect::<Vec<_>>(), files);
                let expected: Vec<_> = located(&full)
                    .into_iter()
                    .filter(|(_, path, _)| named.contains(&path))
                    .collect();
                assert_eq!(located(&report), expected, "{named:?}, {threads} threads");
            }
        }
    }

    #[test]
    fn a_named_file_is_found_by_the_lookups_of_the_others() {
        let fs = linked_theme();
        let checker = recommended()
            .checks(checks().filter(|c| c.code == "UnrecognizedRenderSnippetArguments"));
        let named = checker
            .run_files(&fs, "/theme", ["snippets/page.liquid"])
            .unwrap();
        assert_eq!(located(&named).len(), 1, "{:?}", located(&named));
        let alone: MemoryFs = [(
            "/theme/snippets/page.liquid",
            fs.read_to_string("/theme/snippets/page.liquid".as_ref())
                .unwrap(),
        )]
        .into_iter()
        .collect();
        let walked = checker.run(&alone, "/theme").unwrap();
        assert!(
            walked.offenses.is_empty(),
            "without card.liquid, nothing is unrecognized: {:?}",
            located(&walked)
        );
    }

    #[test]
    fn only_the_named_files_are_checked() {
        let fs = linked_theme();
        let checker = checker(&RECORD_FILE).ignore(["orphan.liquid"]).threads(1);
        let report = checker
            .run_files(
                &fs,
                "/theme",
                [
                    "/theme/snippets/page.liquid",
                    "./blocks/../layout/theme.liquid",
                    "snippets/page.liquid",
                    "snippets/orphan.liquid",
                    "snippets/missing.liquid",
                    "/other/snippets/card.liquid",
                ],
            )
            .unwrap();
        let files = ["/theme/layout/theme.liquid", "/theme/snippets/page.liquid"];
        assert_eq!(report.files, files.map(PathBuf::from));
        assert_eq!(*CHECKED.lock().unwrap(), files.map(path::file_uri));
        let none = checker
            .run_files(&fs, "/theme", Vec::<PathBuf>::new())
            .unwrap();
        assert_eq!((none.files.len(), none.offenses.len()), (0, 0));
    }

    #[test]
    fn a_named_file_is_found_with_each_separator_of_the_platform() {
        let fs = linked_theme();
        let native = Path::new("snippets").join("card.liquid");
        let mut names = vec![native.clone(), Path::new("/theme").join(&native)];
        if cfg!(windows) {
            names.extend(
                ["snippets\\card.liquid", "\\theme/snippets\\card.liquid"].map(PathBuf::from),
            );
        }
        for name in names {
            let report = recommended().run_files(&fs, "/theme", [&name]).unwrap();
            assert_eq!(
                report.files,
                [PathBuf::from("/theme/snippets/card.liquid")],
                "{name:?}"
            );
        }
    }

    #[test]
    #[cfg(unix)]
    fn a_backslash_is_part_of_a_file_name_on_unix() {
        let fs: MemoryFs = [("/theme/snippets/a\\b.liquid", "")].into_iter().collect();
        let checked = |name: &str| {
            let report = recommended().run_files(&fs, "/theme", [name]).unwrap();
            report.files.len()
        };
        assert_eq!(checked("snippets/a\\b.liquid"), 1);
        assert_eq!(checked("snippets/a/b.liquid"), 0);
    }

    #[test]
    fn a_run_of_named_files_can_be_cancelled() {
        let e = recommended()
            .cancelable(&|| true)
            .run_files(&linked_theme(), "/theme", ["snippets/page.liquid"])
            .unwrap_err();
        assert!(e.is_cancelled());
    }

    #[test]
    fn a_kept_run_of_named_files_reports_what_a_new_checker_reports() {
        let kept = recommended().cache(1 << 20);
        let named = ["snippets/page.liquid", "sections/main.liquid"];
        let mut fs = linked_theme();
        kept.run(&fs, "/theme").unwrap();
        // Edits to files that aren't named, then to a named one. Each changes what is reported
        // for the named files.
        let edits = [
            (
                "/theme/snippets/card.liquid",
                "{% doc %}\n@param {string} title\n@param {string} heading\n{% enddoc %}{{ title }}{{ heading }}",
            ),
            (
                "/theme/locales/en.default.json",
                r#"{"hello": "Hi", "bye": "Bye", "gone": "Gone"}"#,
            ),
            (
                "/theme/snippets/page.liquid",
                "{% render 'card', title: 'Hi' %}{{ 'nope' | t }}",
            ),
        ];
        let mut reported = Vec::new();
        for (step, edit) in [None].into_iter().chain(edits.map(Some)).enumerate() {
            if let Some((path, text)) = edit {
                fs.insert_bytes(path, text.into());
            }
            let new = recommended().run_files(&fs, "/theme", named).unwrap();
            let expected = located(&new);
            let report = kept.run_files(&fs, "/theme", named).unwrap();
            assert_eq!(report.files, new.files, "step {step}");
            assert_eq!(located(&report), expected, "step {step}");
            reported.push(expected);
        }
        reported.dedup();
        assert_eq!(
            reported.len(),
            4,
            "each edit changes what is reported: {reported:?}"
        );
    }
}
