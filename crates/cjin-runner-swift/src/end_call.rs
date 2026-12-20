use super::{TestBuilds, place::trim};
use crate::{Record, discard::discard, unique_id::unique_id};
use std::{fs, io, path::{Path, PathBuf}};

impl Drop for TestBuilds {
    fn drop(&mut self) {
        self.end_call();
    }
}

impl TestBuilds {
    pub fn end_call(&self) {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        for (root, mut slot) in std::mem::take(&mut *slots) {
            if let Some(record) = slot.pending {
                if publish(&mut slot.path, &self.cache(&root), &record).is_ok() { continue; }
            }
            discard(&slot.path);
        }
    }
}

fn publish(path: &mut PathBuf, dir: &Path, record: &Record) -> io::Result<()> {
    let destination = dir.join(&record.commit);
    if destination.try_exists()? { return Err(io::ErrorKind::AlreadyExists.into()); }
    cjin_runner::sweep_unplaced(dir);
    fs::create_dir_all(dir)?;
    let id = unique_id();
    let temp = dir.join(format!(".tmp-{id}"));
    fs::rename(&*path, &temp)?;
    *path = temp;
    fs::write(path.join(".cjin-origin"), record.to_json())?;
    fs::rename(&*path, destination)?;
    trim(dir, &id);
    Ok(())
}
