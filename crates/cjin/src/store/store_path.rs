//! Where a repository's database lives.

use std::path::PathBuf;

/// `<state>/ccjin/<repository id>.db`, outside every worktree: `<state>` is `CJIN_STATE_DIR` when set, else
/// `$XDG_STATE_HOME`, else `~/.local/state` (`%LOCALAPPDATA%` on Windows).
pub fn store_path(repository_id: &str) -> Result<PathBuf, String> {
    let file = format!("{repository_id}.db");
    if let Some(dir) = std::env::var_os("CJIN_STATE_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir).join(file));
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
    };
    base.map(|b| b.join("ccjin").join(file)).ok_or_else(|| "No home folder for the database; set CJIN_STATE_DIR.".into())
}
