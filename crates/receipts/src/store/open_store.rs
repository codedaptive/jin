use std::fs;
use std::io;
use std::path::Path;

use crate::directory::{sorted_entries, write_atomic};
use crate::process::process_alive;

use super::layout::{GITIGNORE, GITIGNORE_TEXT, LOCKS, LOGS, MARKS, RECEIPTS, RESULTS, STORE_DIR, TMP};
use super::{load_index, remove_if_present, Store};

/// Opens the store `<repo_root>/.jin/`, making it and its parts when missing, with a `.gitignore` holding
/// `*`. Empties `tmp/` of what earlier writes left there, keeping the file of a write still under way in a live
/// process, then loads the index (`load_index`): the saved one with only the directory files read again whose stamps
/// changed or are racy against its `built_at_ns` (the file system's clock taken before the stamps and reads of the build that wrote it),
/// or built whole from the directory and the store's own receipts when it is missing, unreadable or of another
/// version. The index is saved only when an entry changed; one that cannot be saved is left as it was and the store
/// opens all the same.
pub fn open_store(repo_root: &Path) -> io::Result<Store> {
    let base = repo_root.join(STORE_DIR);
    for part in [TMP, RECEIPTS, LOGS, RESULTS, MARKS, LOCKS] {
        fs::create_dir_all(base.join(part))?;
    }
    empty_tmp(&base.join(TMP))?;
    if fs::read(base.join(GITIGNORE)).ok().as_deref() != Some(GITIGNORE_TEXT.as_bytes()) {
        write_atomic(&base.join(GITIGNORE), GITIGNORE_TEXT.as_bytes(), &base.join(TMP))?;
    }
    let index = load_index(repo_root, &base);
    Ok(Store { root: repo_root.to_path_buf(), base, index })
}

/// Removes every entry of `tmp/` except the file of a write still under way in a live process, so opening the
/// store while another run writes does not break that write, nor a log `Store::stage_log_path` staged for a run
/// still alive. Those files are named by `temp_path`, `<pid>-<n>.part`.
fn empty_tmp(tmp: &Path) -> io::Result<()> {
    for path in sorted_entries(tmp) {
        if writer_alive(&path) {
            continue;
        }
        if path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
            fs::remove_dir_all(&path)?;
        } else {
            remove_if_present(&path)?;
        }
    }
    Ok(())
}

fn writer_alive(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.split_once('-'))
        .and_then(|(pid, _)| pid.parse::<u32>().ok())
        .is_some_and(process_alive)
}
