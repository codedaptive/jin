use super::ChangeKind;

/// One covered file that changed since a receipt, by its repo-relative path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub change: ChangeKind,
}
