//! Each trace has its own open report for this process.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::mem::ManuallyDrop;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::process::parent_id;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};

use crate::executable_path::executable_path;
use crate::record_bytes::record_bytes;
use crate::trace_env::INTACT;

/// The pid changes after a fork. The device and inode tell a reused descriptor from ours.
pub(crate) struct Report {
    pub(crate) folder: PathBuf,
    fd: AtomicI32,
    pid: AtomicU32,
    dev: AtomicU64,
    ino: AtomicU64,
}

impl Report {
    /// Opens this layer's report as soon as the library loads, even if the program reads nothing.
    pub(crate) fn start(folder: PathBuf) -> Self {
        let report = Self {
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

    /// Removes the run's success marker. This needs no spare descriptor or space for a new record.
    pub(crate) fn lost(&self) {
        let _ = fs::remove_file(self.folder.join(INTACT));
    }

    /// Appends one whole record or marks this trace incomplete.
    pub(crate) fn append(&self, bytes: &[u8]) {
        if !self.file().and_then(|mut file| file.write(bytes)).is_ok_and(|n| n == bytes.len()) {
            self.lost();
        }
    }

    /// Reopens after a fork or a close. Each opening writes a complete start record first.
    fn file(&self) -> io::Result<ManuallyDrop<File>> {
        let pid = process::id();
        let fd = self.fd.load(Relaxed);
        if self.pid.load(Relaxed) == pid && fd >= 0 {
            // SAFETY: ManuallyDrop leaves the descriptor open. Check its identity before writing.
            let file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
            if let Ok(meta) = file.metadata() {
                if meta.dev() == self.dev.load(Relaxed) && meta.ino() == self.ino.load(Relaxed) {
                    if meta.nlink() == 0 {
                        self.lost();
                    } else {
                        return Ok(file);
                    }
                }
            }
        }
        let mut file = OpenOptions::new().append(true).create(true).mode(0o600).open(self.folder.join(pid.to_string()))?;
        let start = record_bytes(b'S', &[parent_id().to_string().as_bytes(), &executable_path().unwrap_or_default()]);
        if file.write(&start)? != start.len() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        let meta = file.metadata()?;
        self.dev.store(meta.dev(), Relaxed);
        self.ino.store(meta.ino(), Relaxed);
        self.pid.store(pid, Relaxed);
        self.fd.store(file.as_raw_fd(), Relaxed);
        Ok(ManuallyDrop::new(file))
    }
}
