//! A package's built test binaries and its local compilation graph.

use cjin_rows::Row;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// One package as built in this invocation: each test binary by `<kind>/<target>` (kind `unit` for a library's own
/// tests, `bin` for a program's, `test` for a `tests/` target), the workspace root rustc ran in (its dependency files are
/// relative to it), whether the package has a library (so doctests), and the rows of its local compilation graph:
/// the sources of every local package it links or builds with (section 4).
#[derive(Debug, Clone, Default)]
pub struct CargoBuild {
    pub binaries: BTreeMap<String, PathBuf>,
    pub workspace: PathBuf,
    pub target_dir: PathBuf,
    pub has_lib: bool,
    pub graph: Vec<Row>,
    /// The library test harness uses its own dep-info in place of the normal library.
    pub library_target: Option<String>,
    pub library: Vec<Row>,
    /// The library's doctest names, when they were listed with the rest of its workspace.
    pub doctests: Option<Vec<String>>,
    /// The worktree files the ordinary (not test) compile of the library and of each program read, by the key of its
    /// test binary (`unit/<library>`, `bin/<program>`), when this build compiled it.
    pub normal: BTreeMap<String, BTreeSet<String>>,
}
