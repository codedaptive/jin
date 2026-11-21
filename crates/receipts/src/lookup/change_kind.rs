/// How a covered file differs from the receipt's record of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Covered now, not in the receipt.
    Added,
    /// In the receipt, not covered now.
    Removed,
    /// In both, with another digest.
    Modified,
}
