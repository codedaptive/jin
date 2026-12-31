//! A traced command and the inputs it observed.
use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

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
mod no_temp_folder;
pub use no_temp_folder::NoTempFolder;
mod process;
pub use process::Process;
mod protected_program;
#[cfg(test)]
mod protected_program_tests;
pub use protected_program::protected_program;
mod start_fault;
pub use start_fault::StartFault;
mod traced;
pub use traced::Traced;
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
}
