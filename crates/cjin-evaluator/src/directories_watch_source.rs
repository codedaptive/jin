use super::files_watch_queue::FilesWatchQueue;
use super::watch_paths::WatchPaths;
use super::SystemWatchClock;
use cjin_rows::{CannotWatch, WatchClock, WatchEvent, WatchEventSource, WatchMode, WatchSignal};
use directories_watch_backend::NativeDirectories;
use directories_watch_state::{capture, DirectoriesWatchState};
use read_regular::PathShape;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[path = "directories_watch_backend.rs"]
mod directories_watch_backend;
#[path = "directories_watch_source_new.rs"]
mod directories_watch_source_new;
#[cfg(test)]
#[path = "directories_watch_source_tests.rs"]
mod directories_watch_source_tests;
#[path = "directories_watch_state.rs"]
mod directories_watch_state;

const STOP_CHECK: Duration = Duration::from_millis(50);

pub struct DirectoriesWatchSource {
    active: Mutex<Option<Active>>,
    tracked: Arc<BTreeSet<String>>,
}

struct Active {
    queue: Arc<FilesWatchQueue>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Drop for Active {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn queue(source: &DirectoriesWatchSource) -> Option<Arc<FilesWatchQueue>> {
    source.active.lock().unwrap_or_else(PoisonError::into_inner)
        .as_ref().map(|active| Arc::clone(&active.queue))
}

fn watch_root(root: &Path) -> Result<PathBuf, CannotWatch> {
    let refuse = |cause| CannotWatch { folder: root.into(), cause };
    let folder = plain_path::canonical(root, |_| false).map_err(|error| refuse(error.to_string()))?;
    if read_regular::shape(&folder) != PathShape::Directory {
        return Err(refuse("watch root is not a folder".into()));
    }
    Ok(folder)
}

fn change(native: &mut NativeDirectories, roots: &[PathBuf], removed: &[PathBuf], added: &[PathBuf])
    -> Vec<CannotWatch> {
    removed.iter().for_each(|folder| native.unwatch(folder));
    let mut faults: Vec<_> = added.iter().filter_map(|folder| {
        let error = native.watch(folder).err()?;
        (roots.contains(folder) || !matches!(read_regular::shape(folder), PathShape::Absent | PathShape::Regular))
            .then(|| CannotWatch { folder: folder.clone(), cause: error.to_string() })
    }).collect();
    faults.extend(native.flush().err());
    faults
}

fn start_worker(roots: &[PathBuf], first: &Path, tracked: Arc<BTreeSet<String>>) -> Result<Active, CannotWatch> {
    let since = SystemWatchClock.now();
    let folders = roots.iter().map(|root| watch_root(root)).collect::<Result<Vec<_>, _>>()?;
    let refuse = |cause| CannotWatch { folder: first.into(), cause };
    let mut native = NativeDirectories::new().map_err(|error| refuse(error.to_string()))?;
    let mut state = DirectoriesWatchState::default();
    let paths = WatchPaths { roots: &folders, tracked: Some(&tracked) };
    let signals = state.start(&folders, &mut |removed, added| change(&mut native, &folders, removed, added),
        &mut |path| capture(path, &paths));
    let refused = signals.into_iter().find_map(|signal| match signal {
        WatchSignal::Refused { folder, cause } => Some(CannotWatch { folder, cause }),
        _ => None,
    });
    if let Some(CannotWatch { folder, cause }) = refused {
        let root = folders.iter().position(|root| *root == folder).map(|at| roots[at].clone());
        return Err(CannotWatch { folder: root.unwrap_or(folder), cause });
    }
    let queue = Arc::new(FilesWatchQueue::default());
    let stop = Arc::new(AtomicBool::new(false));
    let (output, stopped) = (Arc::clone(&queue), Arc::clone(&stop));
    let worker = std::thread::Builder::new().spawn(move || {
        let paths = WatchPaths { roots: &folders, tracked: Some(&tracked) };
        while !stopped.load(Ordering::Relaxed) {
            let Some(hint) = native.next(STOP_CHECK) else { continue };
            let signals = state.take(hint, since,
                &mut |removed, added| change(&mut native, &folders, removed, added),
                &mut |path| capture(path, &paths));
            output.publish(signals);
        }
    }).map_err(|error| refuse(error.to_string()))?;
    Ok(Active { queue, stop, worker: Some(worker) })
}

impl WatchEventSource for DirectoriesWatchSource {
    fn start(&self, mode: WatchMode, roots: &[PathBuf]) -> Result<(), CannotWatch> {
        let Some(first) = roots.first() else {
            return Err(CannotWatch { folder: ".".into(), cause: "no watch root supplied".into() });
        };
        if mode != WatchMode::Directories {
            let cause = format!("directories watcher cannot provide {mode:?}");
            return Err(CannotWatch { folder: first.clone(), cause });
        }
        let active = start_worker(roots, first, Arc::clone(&self.tracked))?;
        let previous = self.active.lock().unwrap_or_else(PoisonError::into_inner).replace(active);
        drop(previous);
        Ok(())
    }

    fn try_next(&self, deadline: Instant) -> Option<WatchEvent> {
        queue(self)?.next(deadline, false)
    }

    fn next_until(&self, deadline: Instant) -> Option<WatchEvent> {
        queue(self)?.next(deadline, true)
    }
}
