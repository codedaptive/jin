//! A git question ccvcslib does not answer yet (the root commit, whether the clone is shallow).

use std::path::Path;
use std::process::Command;

/// The lines git prints for `args` in `dir`, or Err with git's message. Only for questions ccvcslib has no call
/// for; everything else goes through ccvcslib.
pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect())
}
