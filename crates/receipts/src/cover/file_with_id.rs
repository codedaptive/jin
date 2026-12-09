use super::EntryContent;

impl EntryContent {
    /// A file entry whose git blob id `id` (lowercase hex) the caller knows, with whether it is executable and its
    /// bytes.
    pub fn file_with_id(executable: bool, bytes: Vec<u8>, id: String) -> EntryContent {
        EntryContent::File { executable, bytes, id: Some(id) }
    }
}
