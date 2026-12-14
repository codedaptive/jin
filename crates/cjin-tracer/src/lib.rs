//! A traced command and the inputs it observed.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What a traced command did: its exit code (None when it did not exit by itself), its output, how long it took,
/// what it read, and the programs the tracer could not see.
#[derive(Default, Clone)]
pub struct Traced {
    pub code: Option<i32>,
    pub why: String,
    pub output: String,
    pub wall: Duration,
    pub reads: BTreeSet<PathBuf>,
    pub kinds: std::collections::BTreeMap<PathBuf, &'static str>,
    /// The installed programs whose bytes were verified against a traced copy.
    pub programs: std::collections::BTreeMap<PathBuf, String>,
    /// Live children stopped after the test ended.
    pub leftovers: Vec<u32>,
    pub unseen: Vec<String>,
}

/// Executes commands with a fixed environment and a time limit.
pub trait Tracer {
    /// Runs `program args` in `cwd` traced, with a fresh scratch home, Jin's program copies (`tools`) first on `PATH`,
    /// only `PATH` and `keep` inherited, a fixed
    /// locale and time zone plus `env`, and a deadline of `limit`.
    fn trace(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        tools: Option<&Path>,
    ) -> Traced;
}
