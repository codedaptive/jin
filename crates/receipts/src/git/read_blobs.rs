use std::path::Path;

use procio::Cmd;

use super::{git_command, parse_cat_file_batch, run_git};
use crate::entries::EntriesError;

/// The contents of the objects `oids` names, in that order, from one `git cat-file --batch` that reads the ids on
/// its stdin one per line. No ids runs nothing.
pub(crate) fn read_blobs(repo: &Path, oids: &[String]) -> Result<Vec<Vec<u8>>, EntriesError> {
    if oids.is_empty() {
        return Ok(Vec::new());
    }
    let stdin = oids.iter().flat_map(|oid| [oid.as_bytes(), b"\n"]).flatten().copied().collect();
    let cmd = Cmd { stdin, ..git_command(repo, vec!["cat-file".into(), "--batch".into()]) };
    parse_cat_file_batch(&run_git(&cmd)?, oids.len())
}
