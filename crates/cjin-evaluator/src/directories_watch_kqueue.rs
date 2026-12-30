use super::DirectoryHint;
use cjin_rows::CannotWatch;
use kqueue::{EventData, EventFilter::EVFILT_VNODE, FilterFlag, Ident, Vnode, Watcher};
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

const O_EVTONLY: i32 = 0x0000_8000;
const O_DIRECTORY: i32 = 0x0010_0000;
const O_NOFOLLOW: i32 = 0x0000_0100;

pub(in super::super) struct NativeDirectories {
    queue: Watcher,
    handles: HashMap<PathBuf, File>,
    folders: HashMap<RawFd, PathBuf>,
    staged: Vec<RawFd>,
}

impl NativeDirectories {
    pub(in super::super) fn new() -> io::Result<Self> {
        Ok(Self {
            queue: Watcher::new()?,
            handles: HashMap::new(),
            folders: HashMap::new(),
            staged: Vec::new(),
        })
    }

    pub(in super::super) fn watch(&mut self, folder: &Path) -> io::Result<()> {
        let handle = File::options().read(true)
            .custom_flags(O_EVTONLY | O_DIRECTORY | O_NOFOLLOW).open(folder)?;
        self.queue.add_file(&handle, EVFILT_VNODE,
            FilterFlag::NOTE_WRITE | FilterFlag::NOTE_EXTEND | FilterFlag::NOTE_RENAME
                | FilterFlag::NOTE_DELETE | FilterFlag::NOTE_REVOKE)?;
        self.unwatch(folder);
        self.staged.push(handle.as_raw_fd());
        self.folders.insert(handle.as_raw_fd(), folder.to_owned());
        self.handles.insert(folder.to_owned(), handle);
        Ok(())
    }

    pub(in super::super) fn flush(&mut self) -> Result<(), CannotWatch> {
        let Some(staged) = self.staged.drain(..).find_map(|fd| self.folders.get(&fd)) else {
            return Ok(());
        };
        self.queue.watch().map_err(|error| {
            let root = staged.ancestors()
                .find(|parent| self.handles.keys().all(|path| path.starts_with(parent)))
                .unwrap_or(Path::new("/"));
            CannotWatch {
                folder: root.to_owned(),
                cause: format!("kqueue registration batch (folder count: {}): {error}", self.handles.len()),
            }
        })
    }

    pub(in super::super) fn unwatch(&mut self, folder: &Path) {
        if let Some(handle) = self.handles.remove(folder) {
            let _ = self.queue.remove_file(&handle, EVFILT_VNODE);
            self.folders.remove(&handle.as_raw_fd());
        }
    }

    pub(in super::super) fn next(&mut self, timeout: Duration) -> Option<DirectoryHint> {
        let event = self.queue.poll(Some(timeout))?;
        let (Ident::Fd(fd), EventData::Vnode(change)) = (event.ident, event.data) else {
            return Some(DirectoryHint::Lost(None));
        };
        directory_hint(change, self.folders.get(&fd).map(PathBuf::as_path))
    }
}

fn directory_hint(change: Vnode, folder: Option<&Path>) -> Option<DirectoryHint> {
    let Some(folder) = folder else { return Some(DirectoryHint::Lost(None)) };
    match change {
        Vnode::Write | Vnode::Extend => Some(DirectoryHint::Folders(vec![folder.to_owned()])),
        Vnode::Rename | Vnode::Delete => {
            let mut folders = vec![folder.to_owned()];
            if let Some(parent) = folder.parent() {
                folders.push(parent.to_owned());
            }
            Some(DirectoryHint::Folders(folders))
        }
        Vnode::Revoke => Some(DirectoryHint::Lost(Some(folder.to_owned()))),
        _ => None,
    }
}

#[cfg(test)]
#[path = "directories_watch_kqueue_tests.rs"]
mod tests;
