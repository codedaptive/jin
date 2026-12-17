//! Each trace has its own open report for this process.

use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::mem::ManuallyDrop;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::process::parent_id;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};

use crate::executable_path::executable_path;
use crate::record_bytes::record_bytes;
use crate::sys::unlink;
use crate::trace_env::INTACT;

/// The pid changes after a fork. The device and inode tell a reused descriptor from ours.
pub(crate) struct Report {
    pub(crate) folder: PathBuf,
    marker: CString,
    fd: AtomicI32,
    pid: AtomicU32,
    dev: AtomicU64,
    ino: AtomicU64,
}

impl Report {
    /// Opens this layer's report as soon as the library loads, even if the program reads nothing.
    pub(crate) fn start(folder: PathBuf) -> Self {
        let report = Self {
            // The folder came from the environment, so it cannot contain a NUL.
            marker: CString::new(folder.join(INTACT).as_os_str().as_bytes()).unwrap_or_default(),
            folder,
            fd: AtomicI32::new(-1),
            pid: AtomicU32::new(0),
            dev: AtomicU64::new(0),
            ino: AtomicU64::new(0),
        };
        if report.file().is_err() {
            report.lost();
        }
        report
    }

    /// Safe even when a signal interrupted recording. The path was built at startup.
    pub(crate) fn remove_marker(&self) -> bool {
        // SAFETY: the report owns the NUL-terminated path for the lifetime of the hook.
        unsafe { unlink(self.marker.as_ptr()) == 0 }
    }

    /// A fork child may be unable to create its own file or remove the marker. In that
    /// case leave an invalid record in the inherited report, unless the fd was reused.
    pub(crate) fn lost(&self) {
        if !self.remove_marker() {
            if let Some((mut file, true)) = self.open_report() {
                let _ = file.write(b"?");
            }
        }
    }

    /// Appends one whole record or marks this trace incomplete.
    pub(crate) fn append(&self, bytes: &[u8]) {
        if !self.file().and_then(|mut file| file.write(bytes)).is_ok_and(|n| n == bytes.len()) {
            self.lost();
        }
    }

    /// Checks the descriptor's identity even after a fork and tells whether the file is still linked.
    fn open_report(&self) -> Option<(ManuallyDrop<File>, bool)> {
        let fd = self.fd.load(Relaxed);
        if fd < 0 {
            return None;
        }
        // SAFETY: ManuallyDrop leaves the descriptor open. Check its identity before writing.
        let file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
        let meta = file.metadata().ok()?;
        (meta.dev() == self.dev.load(Relaxed) && meta.ino() == self.ino.load(Relaxed))
            .then_some((file, meta.nlink() != 0))
    }

    /// Reopens after a fork or a close. Each opening writes a complete start record first.
    fn file(&self) -> io::Result<ManuallyDrop<File>> {
        let pid = process::id();
        if self.pid.load(Relaxed) == pid {
            match self.open_report() {
                Some((file, true)) => return Ok(file),
                Some((_, false)) => self.lost(),
                None => {}
            }
        }
        let start = record_bytes(b'S', &[parent_id().to_string().as_bytes(), &executable_path().unwrap_or_default()]);
        let file = self.started_file(pid, &start)?;
        let meta = file.metadata()?;
        self.dev.store(meta.dev(), Relaxed);
        self.ino.store(meta.ino(), Relaxed);
        self.pid.store(pid, Relaxed);
        self.fd.store(file.as_raw_fd(), Relaxed);
        Ok(ManuallyDrop::new(file))
    }

    /// Publish a new process's report only when its start is complete. A kill in the
    /// constructor then leaves just the parent's launch, never an empty pid file.
    fn started_file(&self, pid: u32, start: &[u8]) -> io::Result<File> {
        let path = self.folder.join(pid.to_string());
        if self.pid.load(Relaxed) != pid {
            // Stage beside reports, inside the private folder the runner removes.
            let mut n = 0u64;
            let (staging, file) = loop {
                let staging = self.folder.with_file_name(format!("starting-{pid}-{n}"));
                match append_start(&staging, start, true) {
                    Ok(file) => break (staging, file),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
                    Err(e) => return Err(e),
                }
            };
            // Only the selected nested trace pauses for the publication fault test.
            if self.folder.with_file_name("delay-link").exists() {
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
            let linked = std::fs::hard_link(&staging, &path);
            let _ = std::fs::remove_file(staging);
            match linked {
                Ok(()) => return Ok(file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        // An exec must keep the previous image's records. Reopening a descriptor also appends.
        append_start(&path, start, false)
    }
}

/// One write keeps the start together even if several threads reopen the report.
fn append_start(path: &Path, start: &[u8], exclusive: bool) -> io::Result<File> {
    let mut file = OpenOptions::new().append(true).create(true).create_new(exclusive).mode(0o600).open(path)?;
    if file.write(start)? != start.len() {
        return Err(io::ErrorKind::WriteZero.into());
    }
    Ok(file)
}
