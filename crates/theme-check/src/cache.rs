//! What a [`crate::Checker`] keeps between runs: the parse of each file and the JSON validations,
//! by the URI and the text that they were made from. A run still reads every file, and it reuses
//! the work of each file whose URI and text are the same as in an earlier run.

use crate::json_validator::{FxBuild, Problem};
use crate::source::{to_source_code, SourceCode};
use std::collections::{BTreeSet, HashMap};
use std::hash::BuildHasher;
use std::sync::{Arc, Mutex, PoisonError};

self_cell::self_cell!(
    /// A file's text and its parse, which borrows the text.
    pub(crate) struct ParsedFile {
        owner: String,
        #[covariant]
        dependent: SourceCode,
    }
);

impl ParsedFile {
    pub(crate) fn source_code(&self) -> &SourceCode<'_> {
        self.borrow_dependent()
    }
}

/// What `JsonValidator::do_validation` returns: each problem, and whether it's an error.
pub(crate) type Validation = Result<Vec<(Problem, bool)>, String>;

enum Work {
    Parse(Arc<ParsedFile>),
    Validation {
        text: Box<str>,
        result: Arc<Validation>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Parse,
    Validation,
}

impl Work {
    fn kind(&self) -> Kind {
        match self {
            Work::Parse(_) => Kind::Parse,
            Work::Validation { .. } => Kind::Validation,
        }
    }

    fn text(&self) -> &str {
        match self {
            Work::Parse(file) => file.borrow_owner(),
            Work::Validation { text, .. } => text,
        }
    }
}

struct Entry {
    uri: Box<str>,
    work: Work,
    bytes: usize,
    used: u64,
}

#[derive(Default)]
struct Entries {
    by_key: HashMap<u64, Entry>,
    /// `(used, key)` of each entry, the least recently used first.
    by_use: BTreeSet<(u64, u64)>,
    clock: u64,
    bytes: usize,
}

impl Entries {
    /// The work of `kind` on `uri` and `text`, which is now the most recently used.
    fn get(&mut self, key: u64, kind: Kind, uri: &str, text: &str) -> Option<&Work> {
        let entry = self
            .by_key
            .get_mut(&key)
            .filter(|e| e.work.kind() == kind && *e.uri == *uri && e.work.text() == text)?;
        self.by_use.remove(&(entry.used, key));
        self.clock += 1;
        entry.used = self.clock;
        self.by_use.insert((entry.used, key));
        Some(&entry.work)
    }

    fn remove(&mut self, key: u64) -> Option<Entry> {
        let entry = self.by_key.remove(&key)?;
        self.by_use.remove(&(entry.used, key));
        self.bytes -= entry.bytes;
        Some(entry)
    }

    /// Adds `entry`, and removes the least recently used entries until they fit in `budget`. The
    /// entries that it removes are returned, to be dropped after the lock is released.
    fn insert(&mut self, key: u64, mut entry: Entry, budget: usize) -> Vec<Entry> {
        let mut removed: Vec<Entry> = self.remove(key).into_iter().collect();
        while self.bytes + entry.bytes > budget {
            let Some(&(_, oldest)) = self.by_use.first() else {
                break;
            };
            removed.extend(self.remove(oldest));
        }
        self.clock += 1;
        entry.used = self.clock;
        self.bytes += entry.bytes;
        self.by_use.insert((entry.used, key));
        self.by_key.insert(key, entry);
        removed
    }
}

/// The work of files, up to `budget` bytes of their text, the least recently used dropped first.
pub(crate) struct Cache {
    budget: usize,
    entries: Mutex<Entries>,
}

impl Cache {
    pub(crate) fn new(budget: usize) -> Self {
        Cache {
            budget,
            entries: Mutex::default(),
        }
    }

    pub(crate) fn budget(&self) -> usize {
        self.budget
    }

    fn entries(&self) -> std::sync::MutexGuard<'_, Entries> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A key for the work of one kind on `uri` and `text`. Work that the hashes of two texts mix up
    /// is only done again: a hit compares the URI and the text.
    fn key(kind: Kind, uri: &str, text: &str) -> u64 {
        FxBuild::default().hash_one((kind, uri, text))
    }

    fn keep(&self, key: u64, entry: Entry) {
        if entry.bytes > self.budget {
            return;
        }
        let removed = self.entries().insert(key, entry, self.budget);
        drop(removed);
    }

    /// `to_source_code(uri, &text)`, or the parse of an earlier run with the same URI and text.
    pub(crate) fn parse(&self, uri: &str, text: String) -> Arc<ParsedFile> {
        let parse = |text| Arc::new(ParsedFile::new(text, |text| to_source_code(uri, text)));
        if self.budget == 0 {
            return parse(text);
        }
        let key = Self::key(Kind::Parse, uri, &text);
        if let Some(Work::Parse(file)) = self.entries().get(key, Kind::Parse, uri, &text) {
            return Arc::clone(file);
        }
        let bytes = uri.len() + text.len();
        let file = parse(text);
        let entry = Entry {
            uri: uri.into(),
            work: Work::Parse(Arc::clone(&file)),
            bytes,
            used: 0,
        };
        self.keep(key, entry);
        file
    }

    /// What `validate` finds in `text` as the file at `uri`, or what an earlier validation of the
    /// same URI and text found.
    pub(crate) fn validation(
        &self,
        uri: &str,
        text: &str,
        validate: impl FnOnce() -> Validation,
    ) -> Arc<Validation> {
        if self.budget == 0 {
            return Arc::new(validate());
        }
        let key = Self::key(Kind::Validation, uri, text);
        if let Some(Work::Validation { result, .. }) =
            self.entries().get(key, Kind::Validation, uri, text)
        {
            return Arc::clone(result);
        }
        let result = Arc::new(validate());
        let messages = match &*result {
            Ok(problems) => problems.iter().map(|(p, _)| p.message.len()).sum(),
            Err(message) => message.len(),
        };
        let entry = Entry {
            uri: uri.into(),
            work: Work::Validation {
                text: text.into(),
                result: Arc::clone(&result),
            },
            bytes: uri.len() + text.len() + messages,
            used: 0,
        };
        self.keep(key, entry);
        result
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries().by_key.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URI: &str = "file:///theme/snippets/a.liquid";

    #[test]
    fn a_parse_is_kept_by_uri_and_text() {
        let cache = Cache::new(1 << 20);
        let a = cache.parse(URI, "{{ a }}".into());
        assert!(Arc::ptr_eq(&a, &cache.parse(URI, "{{ a }}".into())));
        let b = cache.parse(URI, "{{ b }}".into());
        assert!(!Arc::ptr_eq(&a, &b));
        assert_eq!(b.source_code().source, "{{ b }}");
        let other = cache.parse("file:///theme/snippets/b.liquid", "{{ a }}".into());
        assert!(!Arc::ptr_eq(&a, &other));
        assert_eq!(other.source_code().uri, "file:///theme/snippets/b.liquid");
        assert!(Arc::ptr_eq(&a, &cache.parse(URI, "{{ a }}".into())));
    }

    #[test]
    fn a_validation_is_kept_by_uri_and_text() {
        let cache = Cache::new(1 << 20);
        let mut runs = 0;
        let mut validate = |text: &str| {
            cache.validation(URI, text, || {
                runs += 1;
                Ok(Vec::new())
            })
        };
        validate("{}");
        validate("{}");
        validate("[]");
        validate("{}");
        assert_eq!(runs, 2);
    }

    #[test]
    fn the_least_recently_used_work_goes_first() {
        let text = |c: char| c.to_string().repeat(100);
        let cache = Cache::new(3 * (URI.len() + 100));
        let a = cache.parse(URI, text('a'));
        cache.parse(URI, text('b'));
        cache.parse(URI, text('c'));
        assert!(Arc::ptr_eq(&a, &cache.parse(URI, text('a'))));
        cache.parse(URI, text('d'));
        assert_eq!(cache.len(), 3);
        assert!(Arc::ptr_eq(&a, &cache.parse(URI, text('a'))));
        let b = cache.parse(URI, text('b'));
        assert_eq!(cache.len(), 3);
        assert!(Arc::ptr_eq(&b, &cache.parse(URI, text('b'))));
    }

    #[test]
    fn nothing_is_kept_without_a_budget_or_past_it() {
        let cache = Cache::new(0);
        let a = cache.parse(URI, "a".into());
        assert!(!Arc::ptr_eq(&a, &cache.parse(URI, "a".into())));
        let cache = Cache::new(URI.len() + 1);
        cache.parse(URI, "too long".into());
        assert_eq!(cache.len(), 0);
    }
}
