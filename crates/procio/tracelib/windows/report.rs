//! `Report`: this process's report file and what has been written to it, and its one instance. The format is the one
//! procio's `parse_report` reads: one `<kind>\t<field>...\n` line per record (`image`, `cwd`, `path`, `child`,
//! `unseen`). No unit tests: the library runs only inside a Windows process; proved by the Windows ZIT
//! crates/procio/tests/trace_windows.rs.

use std::collections::BTreeSet;
use std::sync::Mutex;

/// `file` is the report's handle (0 until it is open, and when it could not be); `cwd` the folder the last `cwd`
/// line named; `seen` each `<cwd>\t<path>` already written, so a path read again in the same folder is one line.
pub struct Report {
    pub file: usize,
    pub cwd: String,
    pub seen: BTreeSet<String>,
}

pub static REPORT: Mutex<Report> = Mutex::new(Report { file: 0, cwd: String::new(), seen: BTreeSet::new() });
