//! `left_out_contents`: what the index holds for the tracked paths a git folder's sparse checkout leaves out.
//!
//! It reads git's object store, so tests/run_check/left_out_key.rs and tests/run_check/jj_left_out_key.rs prove it on
//! unix; its pure part, which paths are read and by which ids, is `wanted_entries`, with sibling tests.

use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::RevisionEntryKind;
use receipts::EntryContent;

use super::blob_contents::blob_contents;
use super::wanted_entries::wanted_entries;

/// Each path of `left_out` (a tracked path a git folder's sparse patterns leave out, on disk or not, with its index
/// kind) by the content its index entry holds: `wanted_entries` picks the paths and their ids from `ids`
/// (each tracked path's index id, as `index_ids` reads it), then `blob_contents` keys them: only a link's target is
/// read from git, and a file keys by its id. A nested repository is skipped, since `read_folder_typed` reads one at its
/// pin through `blob_contents`; with nothing else to read, git is not run and the map is empty. A path `ids` holds
/// no id for, or a blob read that fails, is an error.
pub(crate) fn left_out_contents(
    repo_root: &Path,
    left_out: &[(String, RevisionEntryKind)],
    ids: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, EntryContent>, String> {
    let wanted = wanted_entries(left_out, ids)?;
    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }
    blob_contents(repo_root, &wanted)
}
