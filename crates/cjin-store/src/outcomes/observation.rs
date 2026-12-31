#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub time: crate::RecordTime,
    pub id: String,
    pub outcome: String,
    pub cjin: Option<String>,
    pub reason: Option<cjin_rows::Reason>,
    pub duration_ms: Option<i64>,
}
