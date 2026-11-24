//! `ChangedPath`: one path that differs from an earlier state to a later one.

use super::ChangeKind;

/// A path, relative to the folder the question names (each `Vcs` method says which), and how it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPath {
    pub path: String,
    pub kind: ChangeKind,
}
