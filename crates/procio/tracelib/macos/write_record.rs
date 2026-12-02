//! `write_record`: appends one record to this process's report file.

use std::fs::File;
use std::io::Write;
use std::mem::ManuallyDrop;
use std::os::unix::io::FromRawFd;

use crate::config::Config;
use crate::record_bytes::record_bytes;
use crate::report_fd::report_fd;

/// Writes the record with one `write` call: the file is opened `O_APPEND`, so records from many threads and
/// processes stay whole. A record that cannot be written is skipped.
pub(crate) fn write_record(config: &Config, kind: u8, fields: &[&[u8]]) {
    let Some(fd) = report_fd(config) else { return };
    // SAFETY: `fd` is the report file `report_fd` keeps open; ManuallyDrop leaves it open.
    let mut file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
    let _ = file.write(&record_bytes(kind, fields));
}
