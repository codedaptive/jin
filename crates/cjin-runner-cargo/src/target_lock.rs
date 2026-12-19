use super::{artifacts::Artifacts, Cargo};
use cjin_runner::HeldLock;
use std::collections::btree_map::Entry;
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::Path;

pub(super) struct TargetLock {
    _file: HeldLock,
    pub(super) last_use: Option<String>,
}

impl TargetLock {
    fn acquire(dir: &Path) -> Result<Option<Self>, String> {
        let error = |e: io::Error| format!("cannot lock Cargo target {}: {e}", dir.display());
        let file = File::options().create(true).truncate(false).read(true).write(true).open(dir.join(".cjin-lock")).map_err(error)?;
        match HeldLock::try_hold(file) {
            Ok(held) => Ok(Some(Self { _file: held, last_use: None })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(e)) => Err(error(e)),
        }
    }
}

impl Artifacts {
    pub(super) fn reserve(&mut self, target: &Path) -> Result<bool, String> {
        fs::create_dir_all(target).map_err(|e| e.to_string())?;
        let dir = target.canonicalize().map_err(|e| e.to_string())?;
        if let Entry::Vacant(entry) = self.locks.entry(dir) {
            let Some(lock) = TargetLock::acquire(entry.key())? else { return Ok(false) };
            entry.insert(lock);
        }
        Ok(true)
    }
}

impl Cargo<'_> {
    pub fn finish_builds(&self) {
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.outputs.lock().unwrap_or_else(|e| e.into_inner()) = Artifacts::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_holder_can_reserve_a_target_only_after_the_first_drops() {
        let dir = tempfile::tempdir().unwrap();
        let (mut first, mut second) = (Artifacts::default(), Artifacts::default());
        assert_eq!(first.reserve(dir.path()), Ok(true));
        assert_eq!(second.reserve(dir.path()), Ok(false));
        drop(first);
        assert_eq!(second.reserve(dir.path()), Ok(true));
    }
}
