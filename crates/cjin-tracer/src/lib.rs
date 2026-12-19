//! A traced command and the inputs it observed.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod protected_program;
#[cfg(test)]
mod protected_program_tests;
pub use protected_program::protected_program;

/// These system utilities can run in place. Even without a trace their paths are inputs.
pub const ACCEPTED_UNSEEN: &[&str] = &[
    "true", "false", "echo", "printf", "sleep", "ps", "pgrep", "kill", "uname", "date", "hostname", "id", "whoami",
    "vm_stat", "sysctl", "sw_vers", "getconf", "launchctl", "lsof",
];

/// A failed copy or a missing trace is never an ordinary protected launch.
pub fn accepted_unseen(entry: &str) -> Option<&str> {
    let path = entry.strip_suffix(" (Protected)")?;
    let name = Path::new(path).file_name()?.to_str()?;
    ACCEPTED_UNSEEN.contains(&name).then_some(path)
}

/// A process and the paths it used, separate from its siblings.
#[derive(Default, Clone)]
pub struct Process {
    pub parent: u32,
    pub image: PathBuf,
    pub paths: std::collections::BTreeMap<PathBuf, &'static str>,
}

/// What a traced command did: its exit code (None when it did not exit by itself), its output, how long it took,
/// what it read, and the programs the tracer could not see.
#[derive(Default, Clone)]
pub struct Traced {
    /// Runtime reads by test thread, used only to identify divergent cases.
    pub named: std::collections::BTreeMap<String, BTreeSet<PathBuf>>,
    pub code: Option<i32>,
    pub processes: std::collections::BTreeMap<u32, Process>,
    pub why: String,
    /// The command ran past its limit and was stopped.
    pub over_limit: bool,
    /// The command's output did not grow for the quiet window it was given, and it was stopped.
    pub quiet: bool,
    pub output: String,
    pub wall: Duration,
    /// The private temp root and paths created by this process tree.
    pub created: BTreeSet<PathBuf>,
    pub writes: BTreeSet<PathBuf>,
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
