//! `left_out_contents`: what the index holds for the tracked paths a git folder's sparse checkout leaves out.
//!
//! It starts git, so it has no unit tests; tests/run_check/left_out_key.rs proves it on unix. The listing runs through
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

/// ccvcslib's bound for a git read.
const GIT_READ_LIMIT: Duration = Duration::from_secs(60);

/// Each path of `left_out` (a tracked path with skip-worktree set, which a git folder's sparse checkout sets, with
/// its index kind) by the content its index entry holds: one `git ls-files -z -s` for the ids, then `blob_contents`.
/// A nested repository is skipped, since it keys by its pin already; with nothing else to read, git is not run and the
/// map is empty. A path the index holds no id for, or a git call that fails, is an error.
pub(crate) fn left_out_contents(
    repo_root: &Path,
    left_out: &[(String, RevisionEntryKind)],
) -> Result<BTreeMap<String, EntryContent>, String> {
    let files: Vec<&(String, RevisionEntryKind)> =
        left_out.iter().filter(|(_, kind)| *kind != RevisionEntryKind::NestedRepository).collect();
    if files.is_empty() {
        return Ok(BTreeMap::new());
    }
    let ids = index_ids(&index_listing(repo_root)?)?;
    let wanted = files
        .into_iter()
        .map(|(path, kind)| match ids.get(path) {
            Some(id) => Ok((path.clone(), *kind, id.clone())),
            None => Err(format!("the index holds no entry for {path}")),
        })
        .collect::<Result<Vec<_>, String>>()?;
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
