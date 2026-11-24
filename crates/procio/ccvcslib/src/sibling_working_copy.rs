//! `SiblingWorkingCopy`: one working copy sharing a store with the others.

use super::Revision;
use std::path::PathBuf;

/// One working copy of a repository: its root as the version-control system prints it, and the revision checked
/// out there (None for a bare entry or one with no revision).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiblingWorkingCopy {
    pub root: PathBuf,
    pub revision: Option<Revision>,
}
