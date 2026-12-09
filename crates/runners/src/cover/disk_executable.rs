//! `disk_executable`: a file's exec bit as the disk keeps it.
//!
//! It reads real metadata, so it has no unit tests; tests/run_check proves the unix side.

/// Whether the file `meta` describes is executable by its mode: `Some` on unix (any of the three exec bits set),
/// `None` off unix, where the disk keeps no exec bit. Where the folder's core.fileMode applies, `exec_bit_git_reads`
/// is the one place that rule lives: it gives `None` where core.fileMode is off.
pub(crate) fn disk_executable(meta: &std::fs::Metadata) -> Option<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Some(meta.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        None
    }
}
