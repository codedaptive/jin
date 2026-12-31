use super::not_known_reason::Reason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NotKnown {
    pub(super) path: String,
    pub(super) reason: Reason,
}
