use super::files_watch_queue::FilesWatchQueue;
use super::files_watch_signals::signals;
use super::SystemWatchClock;
use cjin_rows::{CannotWatch, WatchClock, WatchEvent, WatchEventSource, WatchMode};
#[cfg(target_os = "macos")]
use notify::FsEventWatcher as NativeWatcher;
#[cfg(not(target_os = "macos"))]
use notify::RecommendedWatcher as NativeWatcher;
use notify::{Config, RecursiveMode, Watcher};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

#[path = "files_watch_source_new.rs"]
mod files_watch_source_new;
#[path = "files_watch_source_tracking.rs"]
mod files_watch_source_tracking;
#[cfg(test)]
#[path = "files_watch_source_tests.rs"]
mod files_watch_source_tests;

#[derive(Default)]
pub struct FilesWatchSource {
    active: Mutex<Option<(NativeWatcher, Arc<FilesWatchQueue>)>>,
    tracked: Option<Arc<BTreeSet<String>>>,
}

fn queue(source: &FilesWatchSource) -> Option<Arc<FilesWatchQueue>> {
    source.active.lock().unwrap_or_else(PoisonError::into_inner)
        .as_ref().map(|(_, queue)| Arc::clone(queue))
}

fn watch_root(folder: &Path) -> Result<PathBuf, CannotWatch> {
    let root = plain_path::canonical(folder, |_| false)
        .map_err(|error| CannotWatch { folder: folder.into(), cause: error.to_string() })?;
    #[cfg(target_os = "macos")]
    if root.to_str().is_none() {
        return Err(CannotWatch { folder: folder.into(), cause: "FSEvents requires a UTF-8 path".into() });
    }
    Ok(root)
}

impl WatchEventSource for FilesWatchSource {
    fn start(&self, mode: WatchMode, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        let Some(first) = roots.first() else {
            return Err(CannotWatch { folder: ".".into(), cause: "no watch root supplied".into() });
        };
        if mode != WatchMode::Files {
            return Err(CannotWatch { folder: first.clone(), cause: format!("files watcher cannot provide {mode:?}") });
        }
        let folders = roots.iter().map(|root| watch_root(root)).collect::<Result<Vec<_>, _>>()?;
        let queue = Arc::new(FilesWatchQueue::default());
        let output = Arc::clone(&queue);
        let watched = folders.clone();
        let tracked = self.tracked.clone();
        let since = SystemWatchClock.now();
        let mut watcher = NativeWatcher::new(move |event| {
            output.publish(signals(event, since, &watched, tracked.as_deref()));
        }, Config::default()).map_err(|error| CannotWatch { folder: first.clone(), cause: error.to_string() })?;
        for (folder, root) in folders.iter().zip(roots) {
            watcher.watch(folder, RecursiveMode::Recursive)
                .map_err(|error| CannotWatch { folder: root.clone(), cause: error.to_string() })?;
        }
        let previous = self.active.lock().unwrap_or_else(PoisonError::into_inner).replace((watcher, queue));
        drop(previous);
        Ok(())
    }

    fn try_next(&self) -> Option<WatchEvent> {
        queue(self)?.next(None)
    }

    fn next_until(&self, deadline: Instant) -> Option<WatchEvent> {
        queue(self)?.next(Some(deadline))
    }
}
