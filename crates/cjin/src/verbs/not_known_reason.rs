#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Reason {
    StoreUnusable,
    NotChecked,
    Never,
    Changed,
    Unreadable,
    Unplaced,
    NoLevel,
    Level,
}
