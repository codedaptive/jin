//! problem_from_checks: a check file's problem from the checks crate, as the report shows it.
use crate::report::Problem;

/// `p` with the same file, what and fix; its line and column saturate at `u32::MAX`, which no check file reaches.
pub(crate) fn problem_from_checks(p: &checks::Problem) -> Problem {
    Problem {
        file: p.file.clone(),
        line: u32::try_from(p.line).unwrap_or(u32::MAX),
        col: u32::try_from(p.col).unwrap_or(u32::MAX),
        what: p.what.clone(),
        fix: p.fix.clone(),
    }
}
