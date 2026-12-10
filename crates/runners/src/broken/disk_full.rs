//! `DISK_FULL`: the operating system's own lines for a full disk or a full disk quota (spec s10), which break any run
//! that exited, whatever its kind and its exit code.
//!
//! No sibling unit tests: a constant table holds no logic. `find_broken_tests.rs` proves each line breaks a run.

/// The full-disk lines `find_broken` reads in every run's output, matched as a substring of the trimmed line
/// ignoring case.
pub(crate) const DISK_FULL: &[&str] = &[
    "No space left on device",
    // No full stop: Windows prints `There is not enough space on the disk. (os error 112)`.
    "There is not enough space on the disk",
    "Disk quota exceeded",
    // macOS spells it this way.
    "Disc quota exceeded",
    // No full stop: Windows prints `... exceeded. (os error 1295)`.
    "The requested file operation failed because the storage quota was exceeded",
];
