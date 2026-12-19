use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod accepted_unseen;
#[cfg(test)]
mod accepted_unseen_tests;
pub use accepted_unseen::{accepted_unseen, ACCEPTED_UNSEEN};

/// A process and the paths it used, separate from its siblings.
#[derive(Default, Clone)]
pub struct Process {
    pub parent: u32,
    pub image: PathBuf,
    pub paths: std::collections::BTreeMap<PathBuf, &'static str>,
}

#[derive(Default, Clone)]
pub struct Traced {
    pub named: std::collections::BTreeMap<String, BTreeSet<PathBuf>>,
    pub signal: Option<i32>,
    pub code: Option<i32>,
    pub processes: std::collections::BTreeMap<u32, Process>,
    pub why: String,
    pub told: bool,
    pub over_limit: bool,
    pub quiet: bool,
    pub output: String,
    pub wall: Duration,
    pub created: BTreeSet<PathBuf>,
    pub writes: BTreeSet<PathBuf>,
    pub reads: BTreeSet<PathBuf>,
    pub kinds: std::collections::BTreeMap<PathBuf, &'static str>,
    pub programs: std::collections::BTreeMap<PathBuf, String>,
    pub unseen: Vec<procio::Unseen>,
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

    /// `trace`, also stopping the command once its output has not grown for `quiet` (`Traced::quiet`).
    #[allow(clippy::too_many_arguments)]
    fn trace_quiet(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        keep: &[String],
        env: &[(String, String)],
        limit: Duration,
        quiet: Option<Duration>,
        tools: Option<&Path>,
    ) -> Traced {
        let _ = quiet;
        self.trace(program, args, cwd, keep, env, limit, tools)
    }
}
