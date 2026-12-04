//! Shared harness for the conversion tests that read the Tomet corpus.
//!
//! The tests here convert whole documents and pin the output, so they belong to
//! no single converter crate. Moved from `tomet`'s `tests/` package with the
//! converters (tomet `27f19852`).
//!
//! The directories beside `src/`:
//! - `fixtures/` -- the `.tmt` and `.ctmt` corpus, copied from `tomet`'s
//!   `tests/fixtures/`. Frozen: a fixture changes only when a test needs it to.
//! - `ref/` -- the committed reference output of the snapshot tests
//!   (see [`assert_snapshot`]).
//! - `store/` -- the actual output, written only on a mismatch.
//!   Gitignored.

use std::path::{Path, PathBuf};

/// What a document read with no vault has in scope: the vocabularies tomet carries. What a
/// converter is handed for a corpus file, which belongs to no vault.
pub fn carried(doc: &tomet_ast::Document) -> tomet_semantics::Bindings {
    tomet_semantics::LoadedVocabularies::default().bindings_for(doc)
}

/// Root of this package (`<repo>/tests`).
pub fn package_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn fixtures_dir() -> PathBuf {
    package_dir().join("fixtures")
}

pub fn ref_dir() -> PathBuf {
    package_dir().join("ref")
}

/// Where actual output is written when it does not match the reference,
/// so the two can be diffed by hand. Gitignored.
pub fn store_dir() -> PathBuf {
    package_dir().join("store")
}

/// Every `.tmt` file in the corpus, sorted, as paths relative to
/// `fixtures/` (e.g. `examples/image.meta.tmt`).
pub fn corpus() -> Vec<PathBuf> {
    let root = fixtures_dir();
    let mut out = Vec::new();
    collect(&root, &mut out);
    out.sort();
    out.iter()
        .map(|p| {
            p.strip_prefix(&root)
                .expect("corpus path is under fixtures/")
                .to_path_buf()
        })
        .collect()
}

fn collect(dir: &Path, acc: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => panic!("failed to read corpus directory {dir:?}: {e}"),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, acc);
        } else if path.extension().is_some_and(|ext| ext == "tmt") {
            acc.push(path);
        }
    }
}

pub fn read_fixture(rel: &Path) -> String {
    let path = fixtures_dir().join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path:?}: {e}"))
}

/// Corpus entries that the parser rejects, so no conversion test reads them.
///
/// The list is `tomet`'s (`tests/src/lib.rs`), where the corpus sweep holds it
/// to what the parser does. A fixture here that parses again is converted by
/// nothing until it is taken off.
///
/// Every entry is a `syntax/nexus-invalid-*` fixture: one form the nexus rule
/// refuses (a `@name` or `::name` with no primary group, or a group that cannot
/// stand without one), kept apart because the parser stops at the first error. A
/// nexus test holds each to the place and reason it is refused for. The two
/// `nexus-invalid-declaration-dot*` fixtures are not here: a dotted declaration
/// head is namespaced and parses (the nexus test's `NO_LONGER_REFUSED`).
pub const KNOWN_UNPARSEABLE: &[&str] = &[
    "syntax/nexus-invalid-bare-block.tmt",
    "syntax/nexus-invalid-bare-hr.tmt",
    "syntax/nexus-invalid-combine-data.tmt",
    "syntax/nexus-invalid-connect-args.tmt",
    "syntax/nexus-invalid-connect-data.tmt",
    "syntax/nexus-invalid-connect-name-data.tmt",
    "syntax/nexus-invalid-connect-named.tmt",
    "syntax/nexus-invalid-data-and-id.tmt",
    "syntax/nexus-invalid-data-empty.tmt",
    "syntax/nexus-invalid-data-only.tmt",
    "syntax/nexus-invalid-declaration-bare.tmt",
    "syntax/nexus-invalid-declaration-data.tmt",
    "syntax/nexus-invalid-declaration-id.tmt",
    "syntax/nexus-invalid-heading-connect.tmt",
    "syntax/nexus-invalid-id-only.tmt",
    "syntax/nexus-invalid-inline-data.tmt",
    "syntax/nexus-invalid-inline-id.tmt",
    "syntax/nexus-invalid-list-item-connect.tmt",
];

pub fn is_known_unparseable(rel: &Path) -> bool {
    let key = rel.to_string_lossy().replace('\\', "/");
    KNOWN_UNPARSEABLE.contains(&key.as_str())
}

/// Corpus entries that parse, as `(relative path, source)` pairs.
pub fn parseable_corpus() -> Vec<(PathBuf, String)> {
    corpus()
        .into_iter()
        .filter(|rel| !is_known_unparseable(rel))
        .map(|rel| {
            let src = read_fixture(&rel);
            (rel, src)
        })
        .collect()
}

// ---------------------------------------------------------------------
// Snapshots
// ---------------------------------------------------------------------

fn update_mode() -> bool {
    std::env::var_os("TOMET_UPDATE_REF").is_some_and(|v| !v.is_empty() && v != "0")
}

/// Compares `actual` against the committed reference at `ref/<name>`.
///
/// With `TOMET_UPDATE_REF=1` the reference is rewritten instead of
/// compared. On mismatch the actual output is written to `store/<name>`
/// so the two files can be diffed directly.
///
/// A reference records the output at the time it was written, bugs
/// included, so a mismatch means "this changed", not "this broke". A
/// reference may be empty: a config-only document renders to nothing,
/// because its declarations are invisible in the output formats.
pub fn assert_snapshot(name: &str, actual: &str) {
    let ref_path = ref_dir().join(name);

    if update_mode() {
        // A reference that already says the same thing is left as it is, so
        // a re-run does not undo the repository formatter's layout of a
        // `.json` reference (see `same_snapshot`).
        let unchanged = std::fs::read_to_string(&ref_path)
            .is_ok_and(|expected| same_snapshot(name, &expected, actual));
        if !unchanged {
            write_out(&ref_path, actual);
        }
        return;
    }

    let expected = match std::fs::read_to_string(&ref_path) {
        Ok(text) => text,
        Err(_) => {
            let stored = store_dir().join(name);
            write_out(&stored, actual);
            panic!(
                "no reference output for {name}\n\
                 actual output written to {stored:?}\n\
                 if this is a new snapshot, create it with:\n\
                 \x20   TOMET_UPDATE_REF=1 cargo test -p tomet-convert-tests"
            );
        }
    };

    if !same_snapshot(name, &expected, actual) {
        let stored = store_dir().join(name);
        write_out(&stored, actual);
        panic!(
            "snapshot mismatch for {name}\n\
             {}\n\
             reference: {ref_path:?}\n\
             actual:    {stored:?}\n\
             if the new output is correct, accept it with:\n\
             \x20   TOMET_UPDATE_REF=1 cargo test -p tomet-convert-tests",
            first_difference(&expected, actual)
        );
    }
}

/// Whether `actual` is what the reference `expected` records.
///
/// Text is compared as text. A `.json` reference is compared as the value it
/// parses to: the repository formatter lays a JSON file out its own way
/// (short arrays on one line), the converters write it another, and layout
/// is not what a reference pins -- a snapshot that fails on whitespace the
/// formatter put there cannot be kept green and formatted at once.
fn same_snapshot(name: &str, expected: &str, actual: &str) -> bool {
    if expected == actual {
        return true;
    }
    if !name.ends_with(".json") {
        return false;
    }
    match (
        serde_json::from_str::<serde_json::Value>(expected),
        serde_json::from_str::<serde_json::Value>(actual),
    ) {
        (Ok(expected), Ok(actual)) => expected == actual,
        _ => false,
    }
}

fn write_out(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("failed to create {parent:?}: {e}"));
    }
    std::fs::write(path, contents).unwrap_or_else(|e| panic!("failed to write {path:?}: {e}"));
}

/// A one-line summary of where two outputs first diverge. Enough to see
/// what changed without opening both files; the full text is on disk.
fn first_difference(expected: &str, actual: &str) -> String {
    let mut expected_lines = expected.lines();
    let mut actual_lines = actual.lines();
    let mut line_no = 1;
    loop {
        match (expected_lines.next(), actual_lines.next()) {
            (None, None) => {
                return "outputs differ only in trailing newlines".to_string();
            }
            (Some(e), Some(a)) if e == a => line_no += 1,
            (e, a) => {
                return format!(
                    "first difference at line {line_no}:\n  expected: {}\n  actual:   {}",
                    e.map_or("<end of file>".to_string(), |l| format!("{l:?}")),
                    a.map_or("<end of file>".to_string(), |l| format!("{l:?}")),
                );
            }
        }
    }
}

/// Turns `examples/image.meta.tmt` into `examples/image.meta.<ext>` for
/// naming the reference file of a converted fixture.
pub fn snapshot_name(rel: &Path, ext: &str) -> String {
    let stem = rel.with_extension("");
    format!("{}.{ext}", stem.to_string_lossy().replace('\\', "/"))
}
