//! A test-only package's built test binaries.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Each test target of one package and its binary, and its workspace root, as `cargo test --no-run` built them in this invocation.
#[derive(Debug, Clone, Default)]
pub struct CargoBuild {
    pub binaries: BTreeMap<String, PathBuf>,
    /// The workspace root, which rustc runs in and its dependency files are relative to.
    pub workspace: PathBuf,
}
