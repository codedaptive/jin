use cjin_cases::TestCase;
use std::time::{Instant, SystemTime};

pub struct Ran {
    pub case: TestCase,
    pub outcome: String,
    pub why_error: String,
    pub reason: Option<cjin_rows::Reason>,
    pub seconds: Option<f64>,
    pub result_id: String,
    pub output: String,
    pub rows: Vec<cjin_rows::Row>,
    pub reads: Vec<cjin_rows::Row>,
    pub compiled: std::collections::BTreeSet<String>,
    pub why: Vec<String>,
    pub duration_ms: Option<i64>,
    pub file_duration_ms: Option<i64>,
    pub started: SystemTime,
    pub started_monotonic: Instant,
    pub ended_at: SystemTime,
    pub ended_monotonic: Instant,
    pub evidence: cjin_rows::RunEvidence,
    pub tests_left: Vec<String>,
    pub staged_run: Option<String>,
}
