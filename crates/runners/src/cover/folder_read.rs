//! `FolderRead`: one read of a check's folder, the entries many checks' covered code is taken from.

use receipts::CoverEntry;

/// Every entry git sees in the folder (tracked, and untracked but not ignored), read at one moment from disk (from
/// the index or jj's working-copy commit for a path the folder's sparse patterns leave out), sorted by path. One read
/// serves many checks' `covered_code_in` or `covered_hash_in`.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderRead {
    pub(crate) entries: Vec<CoverEntry>,
}
