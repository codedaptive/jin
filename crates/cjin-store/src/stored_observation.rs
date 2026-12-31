use crate::StoredOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObservation {
    pub id: String,
    pub test: String,
    pub key: String,
    pub time: i64,
    pub outcome: StoredOutcome,
}
