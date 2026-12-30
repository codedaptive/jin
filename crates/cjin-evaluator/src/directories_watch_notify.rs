use super::DirectoryHint;
use cjin_rows::CannotWatch;
use notify::event::ModifyKind;
use notify::{ErrorKind, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::Duration;

pub(in super::super) struct NativeDirectories {
    watcher: RecommendedWatcher,
    hints: Receiver<DirectoryHint>,
}

impl NativeDirectories {
    pub(in super::super) fn new() -> io::Result<Self> {
        let (sender, hints) = channel();
        let watcher = notify::recommended_watcher(move |result| {
            if let Some(hint) = directory_hint(result) {
                let _ = sender.send(hint);
            }
        }).map_err(io::Error::other)?;
        Ok(Self { watcher, hints })
    }

    pub(in super::super) fn watch(&mut self, folder: &Path) -> io::Result<()> {
        self.watcher.watch(folder, RecursiveMode::NonRecursive).map_err(io::Error::other)
    }

    pub(in super::super) fn flush(&mut self) -> Result<(), CannotWatch> {
        Ok(())
    }

    pub(in super::super) fn unwatch(&mut self, folder: &Path) {
        let _ = self.watcher.unwatch(folder);
    }

    pub(in super::super) fn next(&mut self, timeout: Duration) -> Option<DirectoryHint> {
        match self.hints.recv_timeout(timeout) {
            Ok(hint) => Some(hint),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => Some(DirectoryHint::Lost(None)),
        }
    }
}

fn directory_hint(result: notify::Result<Event>) -> Option<DirectoryHint> {
    let event = match result {
        Ok(event) if event.need_rescan() => return Some(DirectoryHint::Lost(None)),
        Ok(event) => event,
        Err(error) => {
            let cause = error.to_string();
            return Some(match (error.kind, error.paths.into_iter().next()) {
                (ErrorKind::MaxFilesWatch | ErrorKind::PathNotFound, Some(folder)) => {
                    DirectoryHint::Refused(CannotWatch { folder, cause })
                }
                _ => DirectoryHint::Lost(None),
            });
        }
    };
    match event.kind {
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)) => {
            let mut folders: Vec<_> = event.paths.iter().filter_map(|path| path.parent()).map(PathBuf::from).collect();
            folders.dedup();
            Some(DirectoryHint::Folders(folders))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "directories_watch_notify_tests.rs"]
mod tests;
