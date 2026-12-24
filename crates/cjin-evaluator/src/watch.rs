use super::kept_since::kept_since;
use super::set_aside::set_aside;
use notify::{Event, EventHandler};
use std::collections::{BTreeSet, BTreeMap};
use std::time::SystemTime;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Changes {
    root: PathBuf,
    tracked: Option<Arc<BTreeSet<String>>>,
    changed: Arc<Mutex<BTreeMap<String, Option<SystemTime>>>>,
    lost: Arc<AtomicBool>,
    change_time: fn(&Path) -> Option<SystemTime>,
}

impl Changes {
    pub fn new(top: &Path) -> Result<Self, String> {
        let root = top.canonicalize().map_err(|e| format!("{}: {e}", top.display()))?;
        Ok(Self {
            root,
            tracked: None,
            changed: Default::default(),
            lost: Default::default(),
            change_time: crate::change_time::change_time,
        })
    }

    pub fn tracking(mut self, tracked: &BTreeSet<String>) -> Self {
        self.tracked = Some(Arc::new(tracked.clone()));
        self
    }

    pub fn with_change_times(mut self, read: fn(&Path) -> Option<SystemTime>) -> Self {
        self.change_time = read;
        self
    }

    pub fn take(&self) -> (BTreeSet<String>, bool) {
        std::thread::sleep(std::time::Duration::from_millis(60));
        let set = std::mem::take(&mut *self.changed.lock().unwrap_or_else(|e| e.into_inner()));
        (set.into_keys().filter(|p| !Path::new(p).ends_with(cjin_tree::BYTECODE_CACHE)).collect(), self.lost.load(Ordering::SeqCst))
    }

    pub fn since(&self, started: SystemTime) -> (BTreeSet<String>, bool) {
        std::thread::sleep(std::time::Duration::from_millis(60));
        (self.kept(started), self.lost.load(Ordering::SeqCst))
    }

    fn kept(&self, started: SystemTime) -> BTreeSet<String> {
        let set = self.changed.lock().unwrap_or_else(|e| e.into_inner());
        set.iter().filter(|(_, time)| kept_since(**time, started)).map(|(path, _)| path.clone()).collect()
    }
}

impl EventHandler for Changes {
    fn handle_event(&mut self, event: notify::Result<Event>) {
        match event {
            Ok(event) if event.need_rescan() => {
                if event.paths.is_empty() || event.paths.iter().any(|path| relevant(&self.root, path, self.tracked.as_deref(), false).is_some() || path == &self.root) {
                    self.lost.store(true, Ordering::SeqCst)
                }
            }
            Ok(event) if !event.kind.is_access() => {
                let timed: Vec<(String, Option<SystemTime>)> = event
                    .paths
                    .iter()
                    .filter_map(|path| relevant(&self.root, path, self.tracked.as_deref(), true).map(|rel| (rel, (self.change_time)(path))))
                    .collect();
                self.changed.lock().unwrap_or_else(|e| e.into_inner()).extend(timed);
            }
            Ok(_) => {}
            Err(_) => self.lost.store(true, Ordering::SeqCst),
        }
    }
}

fn relevant(top: &Path, path: &Path, tracked: Option<&BTreeSet<String>>, include_cache_dir: bool) -> Option<String> {
    let rel = path.strip_prefix(top).ok()?.to_string_lossy().replace('\\', "/");
    let ignored_output = match tracked {
        Some(files) => set_aside(&rel, files),
        None => {
            let first = rel.split('/').next().unwrap_or("");
            [".git", ".jj", ".jin", "target"].contains(&first)
                || first.starts_with("target-")
                || rel.contains("/target/")
        }
    };
    let noise = ignored_output
        || (rel.split('/').any(cjin_tree::python_cache) && !(include_cache_dir && path.ends_with(cjin_tree::BYTECODE_CACHE)));
    (!noise && !rel.is_empty()).then_some(rel)
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod watch_tests;
