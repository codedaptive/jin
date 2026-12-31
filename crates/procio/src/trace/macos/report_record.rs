use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReportRecord {
    Start { ppid: u32, exe: PathBuf },
    Read { path: PathBuf, kind: crate::ReadKind, unresolved: bool },
    Remove { path: PathBuf, unresolved: bool },
    Rename { from: PathBuf, to: PathBuf, unresolved_from: bool, unresolved_to: bool },
    Named { thread: String, path: PathBuf },
    Exec { pid: u32, program: PathBuf },
    Tool { pid: u32, original: PathBuf, copy: Result<PathBuf, String> },
    Protected(PathBuf),
    NoStart(u32),
    ExecFailed,
}
