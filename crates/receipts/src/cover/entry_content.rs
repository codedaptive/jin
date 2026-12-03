/// What one covered entry holds: the part of it the hash is taken over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryContent {
    /// A file, with whether it is executable and its bytes.
    File { executable: bool, bytes: Vec<u8> },
    /// A symbolic link, by the path it points to.
    Link { target: String },
    /// A submodule, by its commit and `uncommitted`, the bytes its caller (runners) builds from its changes not yet
    /// committed: the tracked `git diff` against HEAD (settings pinned), then each untracked, non-ignored path
    /// sorted by path, as path, NUL, a kind byte (`f` file, `x` executable file, `l` link, `d` nested repository),
    /// an 8-byte big-endian length and the content. A nested repository's content is its commit, NUL and its own
    /// such bytes. Empty when the submodule is clean. The entry also stands for a declared submodule whose folder is
    /// absent or empty (not checked out), by its pin with nothing uncommitted, and for an untracked nested repository,
    /// by its commit (an empty one when it has none) and its own such bytes.
    Submodule { commit: String, uncommitted: Vec<u8> },
}

impl EntryContent {
    /// A file entry, with whether it is executable and its bytes.
    pub fn file(executable: bool, bytes: Vec<u8>) -> EntryContent {
        EntryContent::File { executable, bytes }
    }
}
