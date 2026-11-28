//! `build_time`: what a check's run log shows of its build time (spec s7 and s11).

use checks::Check;
use receipts::TimeAnswer;

use super::reader::Reader;
use super::reader_for::reader_for;

/// The build seconds the check's runner reads from `output`, the run's whole log as cli holds it (stdout and stderr
/// in one file). `NotObserved` for a `command` check, a check with no registered runner (a measure, drive or model,
/// an unregistered runner), and a runner whose log shows no build time; never `NotApplicable`, since no runner is
/// shown to have no build step.
pub fn build_time(check: &Check, output: &[u8]) -> TimeAnswer {
    reader_for(check)
        .ok()
        .and_then(Reader::runner)
        .and_then(|runner| runner.build_seconds)
        .and_then(|build_seconds| build_seconds(&String::from_utf8_lossy(output)))
        .map_or(TimeAnswer::NotObserved, TimeAnswer::Measured)
}
