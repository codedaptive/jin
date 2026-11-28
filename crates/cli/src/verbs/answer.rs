//! Answer: what one call of `ccjin` prints and exits with, before run_main writes it.
use crate::savings::Savings;

/// One verb's answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    /// Everything for stdout except the tokens-saved line.
    pub stdout: String,
    pub stderr: String,
    /// The exit code (spec s9).
    pub code: u8,
    /// The saving: Some only for `ccjin run` in a session with at least one counted check and an exit other than 2.
    pub savings: Option<Savings>,
    /// The tokens-saved line, without its newline: Some when `savings` is, except under `--json`.
    pub line: Option<String>,
}
