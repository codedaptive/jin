use super::{artifacts::Artifacts, Cargo};
use cjin_runner::HeldLock;
use std::collections::btree_map::Entry;
use std::fs::{self, File, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(super) struct TargetLock {
    _file: HeldLock,
    holder: PathBuf,
    pub(super) last_use: Option<String>,
}

impl TargetLock {
    fn acquire(dir: &Path, top: &Path) -> Result<Self, String> {
        let error = |e: io::Error| format!("cannot lock Cargo target {}: {e}", dir.display());
        let path = dir.join(".cjin-lock");
        let file = File::options().create(true).truncate(false).read(true).write(true).open(&path).map_err(error)?;
        #[cfg(unix)]
        let opened = file.try_clone().map_err(error)?;
        let holder = dir.join(".cjin-holder");
        let lock = match HeldLock::try_hold(file) {
            #[cfg(unix)]
            Ok(_) if !super::still_locked::still_locked(&path, &opened) => {
                return Err(format!("{BUSY}{} changed while locking", dir.display()));
            }
            Ok(held) => held,
            Err(TryLockError::WouldBlock) => {
                let other = read_holder(&holder);
                return Err(format!(
                    "{BUSY}{} is in use by {other}; Jin does not wait for another cjin. Run this proof again when \
                     that one has finished, or give each its own build folder (CARGO_TARGET_DIR).", dir.display()
                ));
            }
            Err(TryLockError::Error(e)) => return Err(error(e)),
        };
        let note = || -> io::Result<()> {
            let mut note = tempfile::NamedTempFile::new_in(dir)?;
            writeln!(note, "cjin {} in {}", std::process::id(), top.display())?;
            note.persist(&holder).map_err(|e| e.error)?;
            Ok(())
        };
        note().map_err(error)?;
        Ok(Self { _file: lock, holder, last_use: None })
    }
}

impl Drop for TargetLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.holder);
    }
}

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
    pub(super) fn reserve(&mut self, target: &Path, top: &Path) -> Result<(), String> {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let making = super::making::Making::hold(target, true).map_err(|e| e.to_string())?
            .ok_or_else(|| format!("{BUSY}{} is being made by another cjin", target.display()))?;
        fs::create_dir_all(target).map_err(|e| e.to_string())?;
        let result = target.canonicalize().map_err(|e| e.to_string()).and_then(|dir| {
            if let Entry::Vacant(entry) = self.locks.entry(dir) {
                let lock = TargetLock::acquire(entry.key(), top)?;
                entry.insert(lock);
            }
            Ok(())
        });
        if result.as_ref().is_err_and(|error| !error.starts_with(BUSY)) {
            making.keep();
        }
        result
    }
}

pub(super) const BUSY: &str = "4:the Cargo target ";

impl Cargo<'_> {
    pub fn finish_builds(&self) {
        self.end_call();
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.outputs.lock().unwrap_or_else(|e| e.into_inner()) = Artifacts::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_holder_of_a_target_is_told_who_holds_it() {
        let dir = tempfile::tempdir().unwrap();
        let (mut first, mut second) = (Artifacts::default(), Artifacts::default());
        first.reserve(dir.path(), Path::new("/first")).unwrap();
        let error = second.reserve(dir.path(), Path::new("/second")).unwrap_err();
        assert!(error.starts_with("4:") && error.contains(&format!("cjin {} in /first", std::process::id())), "{error}");
        drop(first);
        second.reserve(dir.path(), Path::new("/second")).unwrap();
    }
}
