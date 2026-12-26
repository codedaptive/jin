use super::UnreadKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
    pub kind: UnreadKind,
    pub name: String,
    pub reason: String,
}
