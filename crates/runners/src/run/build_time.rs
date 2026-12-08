//! `build_time`: what a check's run log, given whole, shows of its build time (spec s7 and s11).

use checks::Check;
use receipts::TimeAnswer;

use super::build_time_from::build_time_from;
use crate::text::RunLog;

/// The build seconds the check's runner reads from `output`, the run's whole log as cli holds it (stdout and stderr
/// in one file), decoded once and read line by line as `build_time_from_log` reads a log's file: the same rule.
pub fn build_time(check: &Check, output: &[u8]) -> TimeAnswer {
    build_time_from(check, &RunLog::text(&String::from_utf8_lossy(output)))
}
