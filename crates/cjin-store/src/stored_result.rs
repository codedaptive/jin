#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredResult {
    pub serial: i64,
    pub id: String,
    pub key: String,
    pub outcome: String,
    pub forgotten: bool,
    pub made: Option<((String, String), i64)>,
    pub time: crate::RecordTime,
    pub unread: Option<String>,
}
