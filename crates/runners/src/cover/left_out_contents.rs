//! `left_out_contents`: what the index holds for the tracked paths a git folder's sparse checkout leaves out.
//!
//! It starts git, so tests/run_check/left_out_key.rs and tests/run_check/jj_left_out_key.rs prove it on unix; its pure
//! part, which paths are read and by which ids, is `wanted_entries`, with sibling tests. The listing runs through
//! procio because ccvcslib's `tracked_entries` gives no object id.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use ccvcslib::{git_env_removed, GitEnvPolicy, RevisionEntryKind};
use procio::Cmd;
use receipts::EntryContent;

use super::blob_contents::blob_contents;
use super::index_ids::index_ids;
use super::wanted_entries::wanted_entries;

/// The 60 s cap of ccvcslib's bound for a git read; its 10 s stall limit is not applied here.
const GIT_READ_LIMIT: Duration = Duration::from_secs(60);

/// Each path of `left_out` (a tracked path with skip-worktree set, which a git folder's sparse checkout sets, with
/// its index kind) by the content its index entry holds: `wanted_entries` picks the paths and their ids from one
/// `git ls-files -z -s`, then `blob_contents` reads them. A nested repository is skipped, since it keys by its pin
/// already; with nothing else to read, git is not run and the map is empty. A path the index holds no id for, or a
/// git call that fails, is an error.
pub(crate) fn left_out_contents(
    repo_root: &Path,
    left_out: &[(String, RevisionEntryKind)],
) -> Result<BTreeMap<String, EntryContent>, String> {
    let wanted = wanted_entries(left_out, || index_ids(&index_listing(repo_root)?))?;
    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }
    blob_contents(repo_root, &wanted)
}

/// The output of `git ls-files -z -s` at `repo_root`, run with the environment ccvcslib gives its own git reads.
fn index_listing(repo_root: &Path) -> Result<Vec<u8>, String> {
    let cmd = Cmd {
        args: ["ls-files", "-z", "-s"].map(OsString::from).to_vec(),
        cwd: Some(repo_root.to_path_buf()),
        env: [("LC_ALL", "C"), ("GIT_OPTIONAL_LOCKS", "0"), ("GIT_TERMINAL_PROMPT", "0")]
            .map(|(name, value)| (OsString::from(name), OsString::from(value)))
            .to_vec(),
        env_remove: git_env_removed(GitEnvPolicy::Lifecycle, std::env::vars_os().map(|(name, _)| name)),
        timeout: Some(GIT_READ_LIMIT),
        ..Cmd::new("git")
    };
    let out = procio::run(&cmd).map_err(|err| format!("git ls-files could not run: {err}"))?;
    if out.code != Some(0) {
        return Err(format!("git ls-files failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}
