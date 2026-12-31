use super::holds_table::holds_table;
use crate::opening::open_at::open_at;
use ccsrv_db::{is_local_disk, OpenMode};
use cjin_store::OpenError;
use std::fs::{self, File};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

const SIDECARS: [&str; 3] = ["-wal", "-shm", "-journal"];

pub(crate) fn create_store(new: &Path) -> Result<(), OpenError> {
    if fs::symlink_metadata(new).is_ok_and(|found| !found.is_file()) {
        return Err(OpenError::Unreadable(format!("{} is not a store Jin can read: it is not a regular file", new.display())));
    }
    if let Some(folder) = new.parent() {
        fs::create_dir_all(folder).map_err(|e| failed(folder, e))?;
        is_local_disk(folder).map_err(|file_system| OpenError::NotLocal { path: new.into(), file_system })?;
    }
    let lock_path = new.with_extension("open-lock");
    let lock = File::options().create(true).write(true).truncate(false).open(&lock_path).map_err(|e| failed(&lock_path, e))?;
    lock.lock().map_err(|e| failed(&lock_path, e))?;
    if holds_table(new)? {
        return Ok(());
    }
    let making = new.with_extension("new.db");
    remove(&making)?;
    remove_sidecars(&making)?;
    drop(open_at(&making, OpenMode::Write)?);
    let wal = beside(&making, "-wal");
    if wal.exists() {
        return Err(OpenError::Unreadable(format!("{} was not written back into its store", wal.display())));
    }
    remove_sidecars(new)?;
    fs::rename(&making, new).map_err(|e| failed(new, e))?;
    remove(&making.with_extension("open-lock"))
}

fn remove_sidecars(store: &Path) -> Result<(), OpenError> {
    SIDECARS.iter().try_for_each(|suffix| remove(&beside(store, suffix)))
}

fn beside(store: &Path, suffix: &str) -> PathBuf {
    let mut path = store.as_os_str().to_owned();
    path.push(suffix);
    path.into()
}

fn remove(path: &Path) -> Result<(), OpenError> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(failed(path, e)),
        _ => Ok(()),
    }
}

fn failed(path: &Path, error: Error) -> OpenError {
    OpenError::Unreadable(format!("{}: {error}", path.display()))
}
