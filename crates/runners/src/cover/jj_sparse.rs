//! `jj_sparse`: a jj workspace's sparse patterns and the commit its working copy stands on.
//!
//! It starts jj, so it has no unit tests; tests/run_check/jj_left_out_key.rs proves it. Its parsing,
//! `sparse_list_patterns`, has its own.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use ccvcslib::Revision;
use procio::Cmd;

use super::sparse_list_patterns::sparse_list_patterns;

/// The bound on one jj read, the same as ccvcslib gives a git read: both reads only look at the repository's store,
/// so a run that takes longer is stuck, not slow.
const JJ_READ_LIMIT: Duration = Duration::from_secs(60);

/// For a jj workspace at `repo_root` (one with a `.jj` folder), its sparse patterns (`jj sparse list`, read by
/// `sparse_list_patterns`) and the commit of its working copy (`@`); `None` when `repo_root` holds no `.jj`, a plain
/// git folder. jj is asked, not git: in a jj folder git's index is not jj's working-copy commit, and git cannot see
/// jj's patterns, since jj sets no skip-worktree bit. ccvcslib runs no jj, so jj runs through procio. Each call
/// passes `--ignore-working-copy`, so jj neither snapshots nor writes the folder. A `.jj` that cannot be looked at,
/// a jj that cannot run (not installed, failed to start, timed out), a non-zero exit or an empty or non-UTF-8 commit
/// id is an error.
pub(crate) fn jj_sparse(repo_root: &Path) -> Result<Option<(Vec<String>, Revision)>, String> {
    match std::fs::symlink_metadata(repo_root.join(".jj")) {
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("could not look at {}: {err}", repo_root.join(".jj").display())),
        Ok(_) => {}
    }
    let patterns = sparse_list_patterns(&jj_read(repo_root, &["sparse", "list"])?)?;
    let id = String::from_utf8(jj_read(repo_root, &["log", "-r", "@", "--no-graph", "-T", "commit_id"])?)
        .map_err(|_| "jj printed a commit id that is not UTF-8".to_owned())?;
    let id = id.trim();
    if id.is_empty() {
        return Err("jj printed no commit id for @".to_owned());
    }
    Ok(Some((patterns, Revision(id.to_owned()))))
}

/// The stdout of `jj --ignore-working-copy --no-pager --color=never <args>` run at `repo_root`.
fn jj_read(repo_root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let cmd = Cmd {
        args: ["--ignore-working-copy", "--no-pager", "--color=never"].iter().chain(args).map(OsString::from).collect(),
        cwd: Some(repo_root.to_path_buf()),
        timeout: Some(JJ_READ_LIMIT),
        ..Cmd::new("jj")
    };
    let out = procio::run(&cmd).map_err(|err| format!("jj could not run: {err}"))?;
    if out.code != Some(0) {
        return Err(format!("jj {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}
