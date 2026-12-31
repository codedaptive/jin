#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredOutcome {
    Result(String),
    Skip,
    Damaged(String),
}
