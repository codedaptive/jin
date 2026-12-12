use std::fs;
use std::io;
use std::path::Path;

use crate::directory::{sorted_entries, write_atomic};
use crate::process::process_alive;

use super::layout::{DIGESTS, GITIGNORE, GITIGNORE_TEXT, LOCKS, LOGS, MARKS, QUEUE, RECEIPTS, RESULTS, STORE_DIR, TMP_DIR};
use super::{load_index, remove_if_present, ReceiptsMode, Store};

pub fn open_store_mode(repo_root: &Path, mode: ReceiptsMode) -> io::Result<Store> {
    let base = repo_root.join(STORE_DIR);
    for part in [TMP_DIR, RECEIPTS, LOGS, RESULTS, DIGESTS, MARKS, LOCKS, QUEUE] {
        fs::create_dir_all(base.join(part))?;
    }
    empty_tmp(&base.join(TMP_DIR))?;
    if fs::read(base.join(GITIGNORE)).ok().as_deref() != Some(GITIGNORE_TEXT.as_bytes()) {
        write_atomic(&base.join(GITIGNORE), GITIGNORE_TEXT.as_bytes(), &base.join(TMP_DIR))?;
    }
    let index = load_index(repo_root, &base);
    Ok(Store { root: repo_root.to_path_buf(), base, index, mode })
}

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
