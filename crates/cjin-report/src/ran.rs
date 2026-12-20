use super::NotKept;
use cjin_cases::TestCase;

pub struct Ran {
    pub case: TestCase,
    pub outcome: String,
    pub why_error: String,
    pub seconds: f64,
    pub result_id: String,
    pub output: String,
    pub rows: Vec<cjin_rows::Row>,
    pub reads: Vec<cjin_rows::Row>,
    pub compiled: std::collections::BTreeSet<String>,
    pub why: Vec<String>,
    pub duration_ms: i64,
    pub not_kept: Option<NotKept>,
}
