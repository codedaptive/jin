use crate::{Row, RunEvidence, WatchJudgment, WatchReport, Watcher};
use std::time::{Instant, SystemTime};

pub trait WatchJudge: Watcher {
    fn judge(
        &self,
        start: (SystemTime, Instant),
        reads: &[Row],
        evidence: &RunEvidence,
        reports: &[WatchReport],
    ) -> WatchJudgment;
}
