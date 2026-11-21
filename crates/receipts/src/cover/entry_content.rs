/// What one covered entry holds: the part of it the hash is taken over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryContent {
    /// A file, with whether it is executable and its bytes.
    File { executable: bool, bytes: Vec<u8> },
    /// A symbolic link, by the path it points to.
    Link { target: String },
    /// A submodule, by its commit and the content of any change in it not yet committed.
    Submodule { commit: String, uncommitted: Vec<u8> },
}
