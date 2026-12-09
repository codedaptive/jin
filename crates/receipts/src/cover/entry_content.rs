/// What one covered entry holds: the part of it the hash is taken over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryContent {
    /// A file, with whether it is executable, its bytes and, when the caller knows it, `id`: the git object id
    /// (lowercase hex) git would store for it. Its digest is taken over that id, so when the caller supplies the id, a
    /// checkout whose bytes differ from the stored blob only by git's conversions (CRLF line ends) hashes as the
    /// commit does; without it, the id is computed from the bytes as they are. A folder read (runners) gives a file
    /// with an id and empty bytes; a commit read (`commit_entries`) gives every file its blob id and empty bytes. A
    /// reader that needs the bytes reads them under the repository top (runners' `EntriesReader::at`); a reader with no
    /// top cannot, except for git's empty-blob id, which reads as empty bytes.
    File { executable: bool, bytes: Vec<u8>, id: Option<String> },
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
