#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnreadKind {
    CallRecord,
    EnvDigestRewritten { variable: String },
    Hold,
    InputRecord,
    Receipt,
    ResultRecord { id: Option<String>, serial: Option<i64>, meaning: &'static str },
    StoredRecord { meaning: &'static str },
}
