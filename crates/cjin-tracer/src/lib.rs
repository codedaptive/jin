//! A traced command and the inputs it observed.
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod cannot_start_entry;
#[cfg(test)]
mod cannot_start_entry_tests;
pub use cannot_start_entry::cannot_start_entry;
mod cannot_start_parts;
#[cfg(test)]
mod cannot_start_parts_tests;
pub use cannot_start_parts::cannot_start_parts;
mod cannot_start_program;
#[cfg(test)]
mod cannot_start_program_tests;
pub use cannot_start_program::cannot_start_program;
mod interpreter;
#[cfg(test)]
mod interpreter_tests;
pub use interpreter::interpreter;
mod protected_program;
#[cfg(test)]
mod protected_program_tests;
pub use protected_program::protected_program;
mod start_fault;
pub use start_fault::StartFault;
mod tracer_cannot_start;
#[cfg(test)]
mod tracer_cannot_start_tests;
pub use tracer_cannot_start::tracer_cannot_start;
mod unfinished;
pub use unfinished::Unfinished;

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

#[derive(Default, Clone)]
pub struct Process {
    pub parent: u32,
    pub image: PathBuf,
    pub paths: std::collections::BTreeMap<PathBuf, &'static str>,
    pub writes: BTreeSet<PathBuf>,
}

#[derive(Default, Clone)]
pub struct Traced {
    pub named: std::collections::BTreeMap<String, BTreeSet<PathBuf>>,
    pub signal: Option<i32>,
    pub code: Option<i32>,
    pub processes: std::collections::BTreeMap<u32, Process>,
    pub why: String,
    pub told: bool,
    pub ended_by_jin: bool,
    pub refused: bool,
    pub not_installed: bool,
    pub fault: Option<StartFault>,
    pub unfinished: Option<Unfinished>,
    pub over_limit: bool,
    pub quiet: bool,
    pub output: String,
    pub wall: Duration,
    pub seen: Option<Instant>,
    pub created: BTreeSet<PathBuf>,
    pub writes: BTreeSet<PathBuf>,
    pub reads: BTreeSet<PathBuf>,
    pub kinds: std::collections::BTreeMap<PathBuf, &'static str>,
    pub programs: std::collections::BTreeMap<PathBuf, String>,
    pub unseen: Vec<String>,
}

/// Executes commands with a fixed environment and a time limit.
pub trait Tracer {
    /// Runs `program args` in `cwd` traced, with a fresh scratch home, Jin's program copies (`tools`) first on `PATH`,
    /// only `PATH` and `keep` inherited, a fixed
    /// locale and time zone plus `env`, and a deadline of `limit`.
    fn trace(
        &self,
        program: &OsStr,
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
        program: &OsStr,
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
