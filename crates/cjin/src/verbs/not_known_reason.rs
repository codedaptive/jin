#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reason {
    Never,
    Changed,
    NotChecked,
    StoreUnusable,
}
