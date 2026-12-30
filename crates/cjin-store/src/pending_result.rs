use crate::SavedRun;
use cjin_rows::{Reason, Row};

pub(crate) struct PendingResult {
    test: String,
    key: String,
    rows: Vec<Row>,
    duration_ms: Option<i64>,
    platform: String,
    outcome: String,
    reason: Option<Reason>,
    output: String,
    caller: String,
    group: Option<(String, String, Vec<Row>)>,
}

impl PendingResult {
    pub(crate) fn of(run: &SavedRun<'_>) -> PendingResult {
        PendingResult {
            test: run.test.into(),
            key: run.key.into(),
            rows: run.rows.to_vec(),
            duration_ms: run.duration_ms,
            platform: run.platform.into(),
            outcome: run.outcome.into(),
            reason: run.reason.clone(),
            output: run.output.into(),
            caller: run.caller.into(),
            group: run.group.map(|(name, hash, members)| (name.into(), hash.into(), members.to_vec())),
        }
    }

    pub(crate) fn run(&self) -> SavedRun<'_> {
        SavedRun {
            test: &self.test,
            key: &self.key,
            rows: &self.rows,
            duration_ms: self.duration_ms,
            platform: &self.platform,
            outcome: &self.outcome,
            reason: self.reason.clone(),
            output: &self.output,
            caller: &self.caller,
            group: self.group.as_ref().map(|(name, hash, members)| (name.as_str(), hash.as_str(), members.as_slice())),
        }
    }
}

#[cfg(test)]
#[path = "pending_result_tests.rs"]
mod tests;
