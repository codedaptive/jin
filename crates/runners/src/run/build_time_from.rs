//! `build_time_from`: the build-time rule `build_time_from_log` applies to a run's log.
//!
//! No sibling `build_time_from_tests.rs`: its rule is proved by `build_time_tests.rs`, over logs given as text.

use checks::Check;
use receipts::TimeAnswer;

use super::reader::Reader;
use super::reader_for::reader_for;
use crate::text::RunLog;

/// The build seconds the check's runner reads from `log`. `NotObserved` for a `command` check, a check with no
/// registered runner (a measure, drive or model, an unregistered runner), a runner whose log shows no build time,
/// and a log that could not be read; never `NotApplicable`, since no runner is shown to have no build step.
pub(super) fn build_time_from(check: &Check, log: &RunLog<'_>) -> TimeAnswer {
    reader_for(check)
        .ok()
        .and_then(Reader::runner)
        .and_then(|runner| runner.build_seconds)
        .and_then(|build_seconds| build_seconds(log))
        .filter(|_| log.error().is_none())
        .map_or(TimeAnswer::NotObserved, TimeAnswer::Measured)
}
