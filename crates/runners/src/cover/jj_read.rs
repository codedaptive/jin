//! `jj_read`: one read-only jj command run at a jj workspace, and what it printed.
//!
//! It starts jj, so it has no unit tests; tests/run_check/jj_left_out_key.rs and tests/run_check/outside_state.rs
//! prove it.

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use procio::Cmd;

/// The bound on one jj read: the same 60 s total as ccvcslib gives a git read, but with no stall limit (ccvcslib also
/// stops a git read that prints nothing for 10 s). Both reads only look at the repository's store, so a run that takes
/// longer is stuck, not slow.
const JJ_READ_LIMIT: Duration = Duration::from_secs(60);

/// The stdout of `jj --ignore-working-copy --no-pager --color=never <args>` run at `repo_root`. ccvcslib runs no jj,
/// so jj runs through procio. `--ignore-working-copy` means jj neither snapshots nor writes the folder. A jj that
/// cannot run (not installed, failed to start, timed out) or a non-zero exit is an error.
pub(crate) fn jj_read(repo_root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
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
