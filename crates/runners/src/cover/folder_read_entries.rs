//! `FolderRead::entries`: the entries of a folder read, borrowed.

use receipts::CoverEntry;

use super::folder_read::FolderRead;

impl FolderRead {
    /// Every entry of the read, sorted by path, borrowed, so a caller can digest each entry
    /// (`receipts::entry_digest`) without copying it.
    pub fn entries(&self) -> &[CoverEntry] {
        &self.entries
    }
}
