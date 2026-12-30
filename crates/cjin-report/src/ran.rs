use cjin_cases::TestCase;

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
}
