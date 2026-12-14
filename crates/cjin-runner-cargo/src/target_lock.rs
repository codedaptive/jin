//! Only the open file owns the lock. The neighbouring file is a diagnostic for waiters.
use super::{artifacts::Artifacts, Cargo};
use std::collections::btree_map::Entry;
use std::fs::{self, File, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(super) struct TargetLock {
    _file: File,
    holder: PathBuf,
    pub(super) last_use: Option<String>,
}

impl TargetLock {
    fn acquire(dir: &Path, top: &Path) -> io::Result<Self> {
        let file = File::options().create(true).truncate(false).read(true).write(true).open(dir.join(".cjin-lock"))?;
        let holder = dir.join(".cjin-holder");
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let other = read_holder(&holder);
                eprintln!("cjin: waiting for {other} to finish with {}", dir.display());
                file.lock()?;
            }
            Err(TryLockError::Error(error)) => return Err(error),
        }
        // Replace even a killed owner's note without following an existing symlink.
        let mut note = tempfile::NamedTempFile::new_in(dir)?;
        writeln!(note, "cjin {} in {}", std::process::id(), top.display())?;
        note.persist(&holder)?;
        Ok(Self { _file: file, holder, last_use: None })
    }
}

impl Drop for TargetLock {
    fn drop(&mut self) {
        // Remove our note before closing the lock. Never unlink the lock itself.
        let _ = fs::remove_file(&self.holder);
    }
}

/// A contender can arrive between acquisition and publication. Only the diagnostic has a bounded retry.
fn read_holder(path: &Path) -> String {
    for _ in 0..5 {
        if let Ok(text) = fs::read_to_string(path) {
            if let Some(line) = text.lines().next().filter(|s| s.starts_with("cjin ")) {
                return line.to_owned();
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    "another cjin".into()
}

impl Artifacts {
    /// All aliases of a shared target use the same open file, including during a rebuild.
    pub(super) fn reserve(&mut self, target: &Path, top: &Path) -> Result<(), String> {
        fs::create_dir_all(target).map_err(|e| e.to_string())?;
        let dir = target.canonicalize().map_err(|e| e.to_string())?;
        if let Entry::Vacant(entry) = self.locks.entry(dir) {
            let dir = entry.key();
            let lock = TargetLock::acquire(dir, top).map_err(|e| format!("cannot lock Cargo target {}: {e}", dir.display()))?;
            entry.insert(lock);
        }
        Ok(())
    }
}

impl Cargo<'_> {
    /// Release shared outputs and their build records. Feedback needs only the workspace metadata.
    pub fn finish_builds(&mut self) {
        self.builds.get_mut().unwrap_or_else(|e| e.into_inner()).clear();
        *self.outputs.get_mut().unwrap_or_else(|e| e.into_inner()) = Artifacts::default();
    }
}
