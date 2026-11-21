//! `git_stdout`: what a git command run in a folder writes to stdout.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::ffi::OsString;
use std::path::Path;

use procio::Cmd;

/// Variables that would point git at another repository, index or pathspec reading than the folder's own.
const GIT_REDIRECTS: [&str; 4] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_LITERAL_PATHSPECS"];

/// Runs `git <args>` in `dir` through procio with the variables above removed and returns its stdout. A git that
/// could not start, or that exits other than 0, is an error with git's own words.
pub(crate) fn git_stdout(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let mut cmd = Cmd::new("git");
    cmd.args = args.iter().map(OsString::from).collect();
    cmd.cwd = Some(dir.to_path_buf());
    cmd.env_remove = GIT_REDIRECTS.iter().map(OsString::from).collect();
    let out = procio::run(&cmd).map_err(|err| err.to_string())?;
    if out.code == Some(0) {
        return Ok(out.stdout);
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    Err(match out.code {
        _ if !stderr.is_empty() => stderr,
        Some(code) => format!("git {} exited {code}", args.join(" ")),
        None => format!("git {} was killed by a signal", args.join(" ")),
    })
}
