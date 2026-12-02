//! `report_fd`: this process's report file, `<JIN_TRACE_DIR>/<pid>`.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::mem::ManuallyDrop;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::io::{FromRawFd, IntoRawFd, RawFd};
use std::os::unix::process::parent_id;
use std::process;
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};

use crate::config::Config;
use crate::executable_path::executable_path;
use crate::record_bytes::record_bytes;

/// The open report file, the pid it was opened for, and its device and inode, which tell it from a file the
/// program opened on the same number after closing ours.
static FD: AtomicI32 = AtomicI32::new(-1);
static PID: AtomicU32 = AtomicU32::new(0);
static DEV: AtomicU64 = AtomicU64::new(0);
static INO: AtomicU64 = AtomicU64::new(0);

/// The report file's descriptor, opened again when this process is not the one it was opened for (a fork without
/// an exec) or the descriptor no longer is that file. Each opening writes the `S` record first. None when the file
/// cannot be opened: the record is skipped.
pub(crate) fn report_fd(config: &Config) -> Option<RawFd> {
    let pid = process::id();
    let fd = FD.load(Relaxed);
    if PID.load(Relaxed) == pid && fd >= 0 {
        // SAFETY: `fd` is a descriptor number this library opened; ManuallyDrop never closes it here, and on a
        // number the program closed `metadata` fails or names another file.
        let file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
        if file.metadata().is_ok_and(|meta| meta.dev() == DEV.load(Relaxed) && meta.ino() == INO.load(Relaxed)) {
            return Some(fd);
        }
    }
    let mut file = OpenOptions::new().append(true).create(true).mode(0o600).open(config.reports.join(pid.to_string())).ok()?;
    let start = record_bytes(b'S', &[parent_id().to_string().as_bytes(), &executable_path().unwrap_or_default()]);
    file.write(&start).ok()?;
    let meta = file.metadata().ok()?;
    let fd = file.into_raw_fd();
    DEV.store(meta.dev(), Relaxed);
    INO.store(meta.ino(), Relaxed);
    PID.store(pid, Relaxed);
    FD.store(fd, Relaxed);
    Some(fd)
}
