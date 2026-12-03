use super::EntryContent;

impl EntryContent {
    /// A file entry, with whether it is executable and its bytes; its blob id is not known (computed from the bytes).
    pub fn file(executable: bool, bytes: Vec<u8>) -> EntryContent {
        EntryContent::File { executable, bytes, id: None }
    }
}
