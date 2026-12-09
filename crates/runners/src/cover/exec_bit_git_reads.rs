//! `exec_bit_git_reads`: the one place the core.fileMode rule for a file's exec bit lives.

/// The exec bit git reads from the disk for a file, given `disk`, the bit as the disk keeps it (`disk_executable`:
/// `None` off unix), and `file_mode`, the folder's core.fileMode: `disk` where core.fileMode is on, `None` where it is
/// off, as git then ignores the disk's bit.
pub(crate) fn exec_bit_git_reads(file_mode: bool, disk: Option<bool>) -> Option<bool> {
    disk.filter(|_| file_mode)
}
