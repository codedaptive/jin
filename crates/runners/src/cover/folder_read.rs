//! `FolderRead`: one read of a check's folder, the entries many checks' covered code is taken from.

use std::collections::BTreeSet;
use std::path::PathBuf;

use receipts::CoverEntry;

/// Every entry git sees in the folder (tracked, and untracked but not ignored), read at one moment from disk (from
/// the index or jj's working-copy commit for a path the folder's sparse patterns leave out), sorted by path, and
/// borrowed through `entries()`. A plain file read from disk holds an id and empty bytes: git's id, or, when git
/// cannot give one, the SHA-1 blob id streamed from the file. Left-out content holds what the index or commit
/// gives. One read serves many checks' `covered_code_in` or `covered_hash_in`. `tracked` is every path git tracks in
/// the folder (its index entries, a tracked file deleted from disk and a submodule's gitlink path included),
/// repository-relative with `/` as `entries` has them, which a learning run (`crate::learn`) reads. `root` is the
/// repository top the read was taken from, under which a reader of the entries (`EntriesReader::of`) reads a file
/// whose entry holds only its id. `left_out` is every path the read keyed from left-out content (each path
/// `folder_absences` finds `LeftOut`, in a git folder or a jj workspace), repository-relative with `/`: such a
/// reader reads its file from git's object store by its id, never from disk.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderRead {
    pub(crate) entries: Vec<CoverEntry>,
    pub(crate) tracked: BTreeSet<String>,
    pub(crate) root: PathBuf,
    pub(crate) left_out: BTreeSet<String>,
}
