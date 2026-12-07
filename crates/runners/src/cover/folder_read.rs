//! `FolderRead`: one read of a check's folder, the entries many checks' covered code is taken from.

use std::collections::BTreeSet;
use std::path::PathBuf;

use receipts::CoverEntry;

/// Every entry git sees in the folder (tracked, and untracked but not ignored), read at one moment from disk (from
/// the index or jj's working-copy commit for a path the folder's sparse patterns leave out), sorted by path. A file
/// git gives an id holds that id and empty bytes, except a `Cargo.toml`, which also holds its bytes (`keeps_bytes`);
/// a file with none holds its bytes. One read serves many checks'
/// `covered_code_in` or `covered_hash_in`. `tracked` is every path git tracks in the folder (its index entries, a
/// tracked file deleted from disk and a submodule's gitlink path included), repository-relative with `/` as `entries`
/// has them, which a learning run (`crate::learn`) reads. `root` is the repository top the read was
/// taken from, under which a reader of the entries (`EntriesReader::at`) reads a file whose entry holds only its id.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderRead {
    pub(crate) entries: Vec<CoverEntry>,
    pub(crate) tracked: BTreeSet<String>,
    pub(crate) root: PathBuf,
}
