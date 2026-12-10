//! Report: the facts of one answer of `ccjin`, rendered as plain text or JSON.
use super::{CheckReport, Problem};

/// One verb's answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    /// The verb answered: "run", "status", "proven" or "checks".
    pub verb: &'static str,
    /// One entry per check answered, in the order answered.
    pub checks: Vec<CheckReport>,
    /// The problems found (in the check file, for one), shown before the checks.
    pub problems: Vec<Problem>,
    /// A `--failed` run: only the tests that had failed were run.
    pub partial: bool,
    /// The commit `ccjin proven` was asked about.
    pub commit: Option<String>,
    /// The check ids or paths named on the line (run and status); empty when none were.
    pub asked: Vec<String>,
}
