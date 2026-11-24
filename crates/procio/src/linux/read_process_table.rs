//! `read_process_table`: the process table as it is now, read from `/proc`.
//!
//! No sibling unit tests: it reads the real `/proc`, which a unit test may not. Its part (`parse_proc_stat`) has its
//! own; it is proved by the integration tests in `tests/run_logged.rs` on Linux.

use std::fs;

use crate::linux::parse_proc_stat::parse_proc_stat;
use crate::process_row::ProcessRow;

/// Every process `/proc` lists, or `None` when `/proc` could not be listed: the table is then unreadable, and the
/// hang watch never calls a run hung on it. A process whose `stat` cannot be read (it ended after the listing) or
/// does not parse is left out, since the table is a snapshot.
pub(crate) fn read_process_table() -> Option<Vec<ProcessRow>> {
    let entries = fs::read_dir("/proc").ok()?;
    Some(
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_str().is_some_and(|name| name.bytes().all(|b| b.is_ascii_digit())))
            // Read as bytes: a process may name itself in bytes that are not UTF-8, and the fields around its name
            // are ASCII either way.
            .filter_map(|entry| fs::read(entry.path().join("stat")).ok())
            .filter_map(|bytes| parse_proc_stat(&String::from_utf8_lossy(&bytes)))
            .collect(),
    )
}
