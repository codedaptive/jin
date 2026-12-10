//! `reach_command`: cargo's `ReachCommand`, which reads the package in the check's folder before it narrows a run.
//!
//! No sibling unit tests: it reads files. tests/run_check/reach.rs proves it on packages it makes in a throwaway
//! folder; `reach_words_tests.rs`, `package_lib_tests.rs`, `package_name_tests.rs` and `has_doc_test_tests.rs` prove
//! the pure parts.

use std::fs;
use std::path::Path;

use checks::MANIFEST_FILE;

use super::has_doc_test::has_doc_test;
use super::package_lib::package_lib;
use super::package_name::package_name;
use super::reach_words::reach_words;

/// The check's `run` words narrowed to the test files `files` names (`reach_words`), for the package in `folder`, the
/// check's folder. A narrowed run must never run less than the check's whole run (S-122), and what a whole
/// `cargo test` runs depends on the package: `--lib` only where it has a library (`package_lib`, from
/// `<folder>/Cargo.toml` and whether `<folder>/src/lib.rs` exists), and doc tests, which no target-flag run holds.
/// None, and the check runs whole, when `package_lib` is unsure (no manifest, a workspace manifest, a `[lib] path`), or
/// the package has a library and a `.rs` file under `<folder>/src`, at any depth, holds a doc test (`has_doc_test`), or
/// a folder or file there cannot be read; otherwise as `reach_words` gives. `reach_words` is given the package's own
/// name (`package_name`) only when the check's folder is the repository top (`at_top`), so a run that names a package
/// (`-p`) narrows only when it names the root's own package, whose manifest and source were read here.
/// Only `.rs` files under `<folder>/src` are read for doc tests; source that can lie outside it gives None instead (a
/// `[lib] path` through `package_lib`, a `#[path]` module, set directly or through `cfg_attr`, or an `include!`
/// through `has_doc_test`). Known limit: the source is read as written, so a doc a procedural macro writes into the
/// expanded code is not seen.
pub(crate) fn reach_command(run: &[String], files: &[String], folder: &Path, at_top: bool) -> Option<Vec<String>> {
    let manifest = fs::read_to_string(folder.join(MANIFEST_FILE)).ok();
    let lib = package_lib(manifest.as_deref(), folder.join("src").join("lib.rs").is_file())?;
    if lib && doc_test_under(&folder.join("src"))? {
        return None;
    }
    let own_package = manifest.as_deref().filter(|_| at_top).and_then(package_name);
    reach_words(run, files, own_package.as_deref(), lib)
}

/// Whether a `.rs` file under `dir`, at any depth, holds a doc test, read in sorted order; None when a folder or file
/// cannot be read, since an unread file may hold one.
fn doc_test_under(dir: &Path) -> Option<bool> {
    let mut paths: Vec<_> =
        fs::read_dir(dir).ok()?.map(|entry| entry.map(|entry| entry.path())).collect::<Result<_, _>>().ok()?;
    paths.sort();
    for path in paths {
        let found = if path.is_dir() {
            doc_test_under(&path)?
        } else {
            path.extension().is_some_and(|extension| extension == "rs")
                && has_doc_test(&fs::read_to_string(&path).ok()?)
        };
        if found {
            return Some(true);
        }
    }
    Some(false)
}
