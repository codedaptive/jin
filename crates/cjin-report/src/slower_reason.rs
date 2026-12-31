#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlowerReason {
    TingNotReady,
    StoreUnusable,
    Untraced,
    CheckDeadline,
}
