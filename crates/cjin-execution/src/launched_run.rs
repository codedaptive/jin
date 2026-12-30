use cjin_runner::TestRun;
use cjin_tracer::Traced;
use std::time::{Instant, SystemTime};

pub(crate) fn launched_run(run: &Traced, started: SystemTime, started_monotonic: Instant, (wall, now): (SystemTime, Instant)) -> TestRun {
    let ended_at = run.seen.and_then(|seen| wall.checked_sub(now.saturating_duration_since(seen))).unwrap_or(wall);
    TestRun {
        build_records: Default::default(),
        leftovers: Vec::new(), input_gap: 0, outcome: String::new(), reason: None, fault: None, why: String::new(),
        output: String::new(), duration_ms: None, file_duration_ms: None, rows: Vec::new(), group: None, untracked: Vec::new(),
        started, started_monotonic, ended_at, ended_monotonic: run.seen.unwrap_or(now), evidence: super::evidence_from_trace(run),
    }
}

#[cfg(test)]
#[path = "launched_run_tests.rs"]
mod tests;
