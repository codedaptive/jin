use std::fs;
use std::path::{Path, PathBuf};

use cjin_execution::homebrew;

pub(crate) fn tool_copies(state: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let dir = state.join("tools");
    fs::create_dir_all(&dir).ok()?;
    let dir = plain_path::canonical(&dir, |_| false).ok()?;
    drop_homebrew_links(&dir);
    Some(dir)
}

fn drop_homebrew_links(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if homebrew_link(&entry) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn homebrew_link(entry: &fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|kind| kind.is_symlink())
        && fs::read_link(entry.path()).is_ok_and(|target| target.starts_with(homebrew::PREFIX))
}
