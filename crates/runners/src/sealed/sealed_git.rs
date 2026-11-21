//! `sealed_git`: one git command run in a folder of the sealed copy.
//!
//! No sibling unit tests: it starts git, so it is proved by the integration tests in `tests/run_check`.

use std::path::Path;

use procio::Cmd;

/// Runs `git -c core.autocrlf=false <args>` in `root` with `stdin`, clear of the variables that would point git at
/// another repository or change how it reads pathspecs. A spawn error or a non-zero exit is an error with git's
/// stderr.
pub(crate) fn sealed_git(root: &Path, args: &[&str], stdin: Vec<u8>) -> Result<(), String> {
    let cmd = Cmd {
        args: ["-c", "core.autocrlf=false"].iter().chain(args).map(Into::into).collect(),
        cwd: Some(root.to_path_buf()),
        env_remove: ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_LITERAL_PATHSPECS"].map(Into::into).to_vec(),
        stdin,
        ..Cmd::new("git")
    };
    match procio::run(&cmd) {
        Ok(output) if output.code == Some(0) => Ok(()),
        Ok(output) => {
            Err(format!("could not make the sealed copy: {}", String::from_utf8_lossy(&output.stderr).trim()))
        }
        Err(err) => Err(format!("could not make the sealed copy: {err}")),
    }
}
