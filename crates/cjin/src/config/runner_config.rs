//! One `[[runner]]` table.

use serde::Deserialize;

/// A runner: `kind` is `pytest` or `cargo`; `roots` are the folders it discovers tests in (for cargo, each a
/// test-only package); `program` is the interpreter for pytest (default `python3`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunnerConfig {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub roots: Vec<String>,
    #[serde(default)]
    pub program: Option<String>,
}
