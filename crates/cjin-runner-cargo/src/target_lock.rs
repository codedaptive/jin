use super::{artifacts::Artifacts, holds_checkout::holds_checkout, Cargo};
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
    fn acquire(dir: &Path, top: &Path) -> Result<Self, String> {
        let error = |e: io::Error| format!("cannot lock Cargo target {}: {e}", dir.display());
        let file = File::options().create(true).truncate(false).read(true).write(true).open(dir.join(".cjin-lock")).map_err(error)?;
        let holder = dir.join(".cjin-holder");
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let other = read_holder(&holder);
                return Err(format!(
                    "{BUSY}{} is in use by {other}; Jin does not wait for another cjin. Run this proof again when \
                     that one has finished, or give each its own build folder (CARGO_TARGET_DIR).", dir.display()
                ));
            }
            Err(TryLockError::Error(e)) => return Err(error(e)),
        }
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

const BUSY: &str = "4:the Cargo target ";

impl Cargo<'_> {
    pub(super) fn target_env(&self) -> Vec<(String, String)> {
        self.slot.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|dir| ("CARGO_TARGET_DIR".to_string(), dir.display().to_string())).collect()
    }

    fn fallback_reason(&self, target: &Path, top: &Path) -> Result<Option<String>, String> {
        let has_slot = || self.slot.lock().unwrap_or_else(|e| e.into_inner()).is_some();
        if holds_checkout(target, top) {
            if has_slot() {
                return Err(format!("4:the Cargo build folder {} holds this checkout ({})", target.display(), top.display()));
            }
            return Ok(Some("holds this checkout, so Jin cannot tell what the build reads from what it writes;".into()));
        }
        match self.outputs.lock().unwrap_or_else(|e| e.into_inner()).reserve(target, top) {
            Ok(()) => Ok(None),
            Err(busy) if busy.starts_with(BUSY) && !has_slot() => {
                let by = busy.split(" is in use by ").nth(1).and_then(|rest| rest.split(';').next()).unwrap_or("another cjin");
                Ok(Some(format!("is in use by {by}; Jin does not wait for another cjin (ruling 50), so")))
            }
            Err(error) => Err(error),
        }
    }

    pub(super) fn hold_target(&self, root: &str, meta: std::sync::Arc<serde_json::Value>) -> Result<std::sync::Arc<serde_json::Value>, String> {
        let top = self.ctx.evaluator.top();
        let target = meta["target_directory"].as_str().ok_or("missing Cargo target directory")?;
        let Some(reason) = self.fallback_reason(Path::new(target), top)? else { return Ok(meta) };
        let base = self.ctx.state.join("cargo-target");
        for n in 0.. {
            let dir = base.join(n.to_string());
            match self.outputs.lock().unwrap_or_else(|e| e.into_inner()).reserve(&dir, top) {
                Ok(()) => {
                    self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                        "cargo: the build folder {target} {reason} this proof built in a folder of its own ({}), from the start.", dir.display()
                    ));
                    *self.slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir);
                    self.metadata.lock().unwrap_or_else(|e| e.into_inner()).clear();
                    return self.workspace_meta(root);
                }
                Err(busy) if busy.starts_with(BUSY) => continue,
                Err(error) => return Err(error),
            }
        }
        unreachable!("an unbounded range always yields")
    }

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
