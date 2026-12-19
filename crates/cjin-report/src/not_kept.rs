use super::NotKeptReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotKept {
    pub reason: NotKeptReason,
    pub path: String,
}
