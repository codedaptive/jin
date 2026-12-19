use crate::Reason;
use cjin_rows::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestRun {
    pub leftovers: Vec<String>,
    pub input_gap: usize,
    pub outcome: String,
    pub reason: Option<Reason>,
    pub why: String,
    pub output: String,
    pub duration_ms: i64,
    pub rows: Vec<Row>,
    pub group: Option<(String, String, Vec<Row>)>,
}
