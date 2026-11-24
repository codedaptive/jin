//! `ChangeKind`: how a path changed from an earlier state to a later one.

/// What happened to one path from the earlier state (a revision) to the later one (a revision or the working tree).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    /// The path exists in the later state only.
    Added,
    /// The path exists in both, with different content or type.
    Changed,
    /// The path exists in the earlier state only.
    Deleted,
    /// The path was moved or copied here from `from` (a copy is reported as a rename, as the fork reports it).
    Renamed { from: String },
}
