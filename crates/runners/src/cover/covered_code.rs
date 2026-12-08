//! `CoveredCode`: a check's folder as it stood when it was read, and the hash of what the check covers in it.

use receipts::CoverEntry;

/// Every entry of the folder that git sees (tracked, and untracked but not ignored), as `read_folder` read them at one
/// moment from disk (from the commit or the index for a tracked path the folder's sparse patterns, git's or jj's,
/// leave out, even one on disk in a git folder), and the covered-code hash over the entries the check covers (spec
/// s8). A plain file read from disk holds an id and no bytes; a sealed run writes out `entries`, taking such a file
/// from disk or git's object store.
#[derive(Debug, Clone, PartialEq)]
pub struct CoveredCode {
    /// Every entry git sees, sorted by path; a tracked file deleted from the folder is not one, but a declared
    /// submodule whose folder is absent is, by its pin, and so is a tracked path the folder's sparse patterns leave
    /// out: outside a git folder's patterns by its index entry, on disk or not, and outside a jj workspace's patterns
    /// by jj's working-copy commit.
    pub entries: Vec<CoverEntry>,
    /// `receipts::code_hash_borrowed` over the entries the check covers.
    pub hash: String,
}
