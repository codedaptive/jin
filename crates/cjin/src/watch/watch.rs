//! The operating system's file events for the worktree.

use notify::{Event, RecursiveMode, Watcher};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// A watch on the worktree, started before anything is hashed: every path an event names (outside git's folders and
/// build output), and whether an event was lost or the watch failed, which refuses the run.
pub struct Watch {
    top: PathBuf,
    changed: Arc<Mutex<BTreeSet<String>>>,
    lost: Arc<AtomicBool>,
    _watcher: notify::RecommendedWatcher,
}

impl Watch {
    /// Starts watching `top` recursively. Err when the system refuses the watch.
    pub fn start(top: &Path) -> Result<Watch, String> {
        let top = std::fs::canonicalize(top).map_err(|e| format!("{}: {e}", top.display()))?;
        let changed = Arc::new(Mutex::new(BTreeSet::new()));
        let lost = Arc::new(AtomicBool::new(false));
        let (seen, missed, root) = (changed.clone(), lost.clone(), top.clone());
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| match event {
            Ok(event) if event.need_rescan() => missed.store(true, Ordering::SeqCst),
            Ok(event) if !event.kind.is_access() => {
                let mut set = seen.lock().unwrap_or_else(|e| e.into_inner());
                for path in &event.paths {
                    if let Some(rel) = relevant(&root, path) {
                        set.insert(rel);
                    }
                }
            }
            Ok(_) => {}
            Err(_) => missed.store(true, Ordering::SeqCst),
        })
        .map_err(|e| format!("4:cannot watch {}: {e}", top.display()))?;
        watcher.watch(&top, RecursiveMode::Recursive).map_err(|e| format!("4:cannot watch {}: {e}", top.display()))?;
        Ok(Watch { top, changed, lost, _watcher: watcher })
    }

    /// The worktree paths changed since the last call (after a short wait for events in flight), and whether any
    /// event was lost.
    pub fn take(&self) -> (BTreeSet<String>, bool) {
        std::thread::sleep(std::time::Duration::from_millis(60));
        let set = std::mem::take(&mut *self.changed.lock().unwrap_or_else(|e| e.into_inner()));
        (set, self.lost.load(Ordering::SeqCst))
    }

    /// The worktree's canonical top.
    pub fn top(&self) -> &Path {
        &self.top
    }
}

/// `path` relative to the worktree, or None for git's and jj's folders, build output and bytecode caches.
fn relevant(top: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(top).ok()?.to_string_lossy().replace('\\', "/");
    let first = rel.split('/').next().unwrap_or("");
    let noise = [".git", ".jj", "target"].contains(&first) || rel.contains("/target/") || rel.contains("__pycache__") || rel.contains(".pytest_cache");
    (!noise && !rel.is_empty()).then_some(rel)
}
