//! The operating system's file events for the worktree.

use notify::{Event, EventHandler};
use std::collections::{BTreeSet, BTreeMap};
use std::time::SystemTime;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The event handler and the proof share changed paths and a sticky lost-event flag.
#[derive(Clone)]
pub struct Changes {
    root: PathBuf,
    changed: Arc<Mutex<BTreeMap<String, SystemTime>>>,
    lost: Arc<AtomicBool>,
}

impl Changes {
    /// Uses the same absolute paths as the operating system's event source.
    pub fn new(top: &Path) -> Result<Self, String> {
        let root = top.canonicalize().map_err(|e| format!("{}: {e}", top.display()))?;
        Ok(Self { root, changed: Default::default(), lost: Default::default() })
    }

    /// Drains changed paths after allowing pending events to arrive. Lost events invalidate the whole proof.
    pub fn take(&self) -> (BTreeSet<String>, bool) {
        std::thread::sleep(std::time::Duration::from_millis(60));
        let set = std::mem::take(&mut *self.changed.lock().unwrap_or_else(|e| e.into_inner()));
        (set.into_keys().filter(|p| !Path::new(p).ends_with(cjin_tree::BYTECODE_CACHE)).collect(), self.lost.load(Ordering::SeqCst))
    }

    /// Include cache directory events so overlapping tests can account for the parent's timestamp.
    pub fn since(&self, started: SystemTime) -> (BTreeSet<String>, bool) {
        std::thread::sleep(std::time::Duration::from_millis(60));
        let set = self.changed.lock().unwrap_or_else(|e| e.into_inner());
        let paths = set.iter().filter(|(_, time)| **time >= started).map(|(path, _)| path.clone()).collect();
        (paths, self.lost.load(Ordering::SeqCst))
    }
}

impl EventHandler for Changes {
    fn handle_event(&mut self, event: notify::Result<Event>) {
        match event {
            // A rescan request names the folder whose events were dropped: one inside build output or git's own
            // folders loses nothing Jin reads; anywhere else (or with no folder named) the proof is void.
            Ok(event) if event.need_rescan() => {
                if event.paths.is_empty() || event.paths.iter().any(|path| relevant(&self.root, path, false).is_some() || path == &self.root) {
                    self.lost.store(true, Ordering::SeqCst)
                }
            }
            Ok(event) if !event.kind.is_access() => {
                let mut set = self.changed.lock().unwrap_or_else(|e| e.into_inner());
                let now = SystemTime::now();
                set.extend(event.paths.iter().filter_map(|path| relevant(&self.root, path, true)).map(|path| (path, now)));
            }
            Ok(_) => {}
            Err(_) => self.lost.store(true, Ordering::SeqCst),
        }
    }
}

/// `path` relative to the worktree, or None for git's, jj's and Jin 1's folders, build output and bytecode caches.
fn relevant(top: &Path, path: &Path, include_cache_dir: bool) -> Option<String> {
    let rel = path.strip_prefix(top).ok()?.to_string_lossy().replace('\\', "/");
    let first = rel.split('/').next().unwrap_or("");
    let noise = [".git", ".jj", ".jin", "target"].contains(&first)
        || first.starts_with("target-")
        || rel.contains("/target/")
        || (rel.split('/').any(cjin_tree::python_cache) && !(include_cache_dir && path.ends_with(cjin_tree::BYTECODE_CACHE)));
    (!noise && !rel.is_empty()).then_some(rel)
}
