use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, PoisonError};

#[derive(Default)]
pub(super) struct Marks {
    #[cfg(not(windows))]
    pub(super) folder: std::sync::OnceLock<PathBuf>,
    reported: Mutex<BTreeMap<PathBuf, bool>>,
    arrival: Condvar,
}

impl Marks {
    #[cfg(not(windows))]
    pub(super) fn issue(&self, folder: &Path) -> PathBuf {
        let mut marks = self.reported.lock().unwrap_or_else(PoisonError::into_inner);
        let mark = folder.join(marks.len().to_string());
        marks.insert(mark.clone(), false);
        mark
    }

    pub(super) fn is_mark(&self, path: &Path) -> bool {
        self.reported.lock().unwrap_or_else(PoisonError::into_inner).contains_key(path)
    }

    pub(super) fn arrive(&self, paths: &[PathBuf]) {
        let mut marks = self.reported.lock().unwrap_or_else(PoisonError::into_inner);
        for path in paths {
            if let Some(arrived) = marks.get_mut(path) {
                *arrived = true;
            }
        }
        self.arrival.notify_all();
    }

    #[cfg(not(windows))]
    pub(super) fn wait(&self, mark: &Path, deadline: std::time::Duration) -> bool {
        let marks = self.reported.lock().unwrap_or_else(PoisonError::into_inner);
        let (_marks, waited) = self.arrival
            .wait_timeout_while(marks, deadline, |marks| marks.get(mark) != Some(&true))
            .unwrap_or_else(PoisonError::into_inner);
        !waited.timed_out()
    }
}

#[cfg(not(windows))]
pub(super) struct MarkFolder(pub(super) PathBuf);

#[cfg(not(windows))]
impl Drop for MarkFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, not(windows)))]
#[path = "watch_mark_tests.rs"]
mod watch_mark_tests;
