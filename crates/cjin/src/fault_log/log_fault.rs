use super::{append_line::append_line, fault_line, utc_text, ENABLED};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicBool, Ordering}, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

static LOGGED: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());

pub(crate) fn log_fault(tool: &str, reason: &str) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if !LOGGED.lock().unwrap_or_else(|e| e.into_inner()).insert((tool.to_owned(), reason.to_owned())) {
        return;
    }
    let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let Some(root) = std::env::var_os(home).filter(|s| !s.is_empty()) else {
        warn(Path::new("~/.local/state/code-chi/tool-faults.log"), &format!("{home} is not set"));
        return;
    };
    let path = PathBuf::from(root).join(".local/state/code-chi/tool-faults.log");
    let time = utc_text(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs());
    let minutes = crate::STARTED.get().map_or(0.0, |start| start.elapsed().as_secs_f64() / 60.0);
    let version = if tool == "ccjin" { crate::jin_version::jin_version() } else { "unknown".into() };
    let cwd = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(error) => return warn(&path, &error.to_string()),
    };
    let folder = cjin_repo_git::worktree_top(&cwd).unwrap_or(cwd);
    let line = fault_line(&time, tool, &version, reason, &folder.to_string_lossy(), minutes);
    if let Err(error) = append_line(&path, &line) {
        warn(&path, &error);
    }
}

fn warn(path: &Path, error: &str) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        eprintln!("cjin: the fault log {} could not be written: {error}", path.display());
    }
}
