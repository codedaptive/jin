use super::{artifacts::Artifacts, Cargo};
use cjin_runner::HeldLock;
use std::collections::btree_map::Entry;
use std::fs::{self, File};
use std::io;
use std::path::Path;

pub(super) struct TargetLock {
    _file: HeldLock,
    pub(super) last_use: Option<String>,
}

impl TargetLock {
    fn acquire(dir: &Path) -> Result<Self, String> {
        let error = |e: io::Error| format!("cannot lock Cargo target {}: {e}", dir.display());
        let file = File::options().create(true).truncate(false).read(true).write(true).open(dir.join(".cjin-lock")).map_err(error)?;
        Ok(Self { _file: HeldLock::hold(file).map_err(error)?, last_use: None })
    }
}

impl Artifacts {
    pub(super) fn reserve(&mut self, target: &Path) -> Result<(), String> {
        fs::create_dir_all(target).map_err(|e| e.to_string())?;
        let dir = target.canonicalize().map_err(|e| e.to_string())?;
        if let Entry::Vacant(entry) = self.locks.entry(dir) {
            let lock = TargetLock::acquire(entry.key())?;
            entry.insert(lock);
        }
        Ok(())
    }
}

impl Cargo<'_> {
    pub fn finish_builds(&self) {
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.outputs.lock().unwrap_or_else(|e| e.into_inner()) = Artifacts::default();
    }
}
