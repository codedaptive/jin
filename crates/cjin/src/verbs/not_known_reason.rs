#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reason {
    Never,
    Changed,
    Level,
    Unplaced,
    NotChecked,
    StoreUnusable,
}
