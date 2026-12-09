//! Answer: what one call of `ccjin` prints and exits with, before run_main writes it.
use crate::savings::{RunsCall, Savings};

/// One verb's answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    /// Everything for stdout except the tokens-saved line.
    pub stdout: String,
    pub stderr: String,
    /// The exit code (spec s9).
    pub code: u8,
    /// The saving: Some only for `ccjin run` in a session with at least one counted check, unless it exits 2 with no
    /// check answered or run.
    pub savings: Option<Savings>,
    /// The tokens-saved line, without its newline: Some when `savings` is, except under `--json`.
    pub line: Option<String>,
    /// The call's line for the record of runs: Some for a `ccjin run` call that reached verb_run, unless it exits 2
    /// with no check answered or run; None for every other verb and for a usage error.
    pub runs: Option<RunsCall>,
}
