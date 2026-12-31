#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenCall {
    pub id: i64,
    pub pid: u32,
    pub started_ms: i64,
}
