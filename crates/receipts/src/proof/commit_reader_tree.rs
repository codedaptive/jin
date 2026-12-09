use ccvcslib::RevisionEntry;

use super::CommitReader;

impl CommitReader {
    /// The commit's tree as this reader holds it.
    pub(crate) fn tree(&self) -> &[RevisionEntry] {
        &self.tree
    }
}
