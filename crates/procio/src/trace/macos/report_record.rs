use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReportRecord {
    Start {
        ppid: u32,
        exe: PathBuf,
    },
    Read { base: PathBuf, path: PathBuf, kind: crate::ReadKind },
    Named { thread: String, base: PathBuf, path: PathBuf },
    Exec { pid: u32, program: PathBuf, base: PathBuf },
    ArgumentsOnly,
    NoStart(u32),
    ExecFailed,
}
