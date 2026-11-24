//! `NestedPin`: one nested repository the index records, with the revision it pins.

use super::Revision;

/// A nested repository the index records: its path from the top of the working copy, and the revision it is
/// pinned at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedPin {
    pub path: String,
    pub revision: Revision,
}
