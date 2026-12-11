//! Answer: what one call of `ccjin` prints and exits with, before run_main_env writes it.
use crate::moot::MootEvent;
use crate::savings::{RunsCall, Savings};

/// One verb's answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    /// Everything for stdout except the tokens-saved line.
    pub stdout: String,
    pub stderr: String,
    /// The exit code (spec s9).
    pub code: u8,
    /// The saving: Some only for `ccjin run` with at least one counted check, unless it exits 2 with no check
    /// answered or run.
    pub savings: Option<Savings>,
    /// The tokens-saved line, without its newline: Some when `savings` is, except under `--json`. Whether it prints
    /// is decided by the switch in `run_main_env`, not here.
    pub line: Option<String>,
    /// The call's line for the record of runs: Some for a `ccjin run` call that reached verb_run, unless it exits 2
    /// with no check answered or run; None for every other verb and for a usage error.
    pub runs: Option<RunsCall>,
    /// The events MOOT-aware mode files (spec s16): Some for a `run`, `learn` or `reproduce` answer that files, holding
    /// the events it met, maybe none; None when it exits 2, except a `learn` whose cover leaves a path out, and None
    /// for every other verb and for a usage error.
    pub moot: Option<Vec<MootEvent>>,
}
