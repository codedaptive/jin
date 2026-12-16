//! Only the open file owns the lock. The neighbouring file names the holder to a second process, which refuses.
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
    /// The lock of the build folder `dir`, for this process. Jin never waits for another `cjin` (ruling 50): when one
    /// holds the folder, Err names it and the two ways out.
    fn acquire(dir: &Path, top: &Path) -> Result<Self, String> {
        let error = |e: io::Error| format!("cannot lock Cargo target {}: {e}", dir.display());
        let file = File::options().create(true).truncate(false).read(true).write(true).open(dir.join(".cjin-lock")).map_err(error)?;
        let holder = dir.join(".cjin-holder");
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let other = read_holder(&holder);
                return Err(format!(
                    "3:the Cargo target {} is in use by {other}; Jin does not wait for another cjin. Run this proof again when \
                     that one has finished, or give each its own build folder (CARGO_TARGET_DIR).", dir.display()
                ));
            }
            Err(TryLockError::Error(e)) => return Err(error(e)),
        }
        // Replace even a killed owner's note without following an existing symlink.
        let note = || -> io::Result<()> {
            let mut note = tempfile::NamedTempFile::new_in(dir)?;
            writeln!(note, "cjin {} in {}", std::process::id(), top.display())?;
            note.persist(&holder).map_err(|e| e.error)?;
            Ok(())
        };
        note().map_err(error)?;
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
            let lock = TargetLock::acquire(dir, top)?;
            entry.insert(lock);
        }
        Ok(())
    }
}

impl Cargo<'_> {
    /// Release shared outputs and their build records. Feedback needs only the workspace metadata.
    pub fn finish_builds(&self) {
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.outputs.lock().unwrap_or_else(|e| e.into_inner()) = Artifacts::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_holder_of_a_target_refuses_and_names_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let (mut first, mut second) = (Artifacts::default(), Artifacts::default());
        first.reserve(dir.path(), Path::new("/first")).unwrap();
        let refusal = second.reserve(dir.path(), Path::new("/second")).unwrap_err();
        assert!(refusal.starts_with("3:") && refusal.contains(&format!("cjin {} in /first", std::process::id())), "{refusal}");
        drop(first);
        second.reserve(dir.path(), Path::new("/second")).unwrap();
    }
}
