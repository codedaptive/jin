use crate::RecordTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamagedRecord {
    pub time: RecordTime,
    pub id: String,
    pub reason: String,
}
