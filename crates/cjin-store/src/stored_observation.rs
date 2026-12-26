use crate::StoredOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObservation {
    pub id: String,
    pub test: String,
    pub key: String,
    pub time: crate::RecordTime,
    pub outcome: StoredOutcome,
    pub reason: Option<cjin_rows::Reason>,
}
