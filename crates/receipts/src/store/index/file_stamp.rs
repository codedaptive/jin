use serde::{Deserialize, Serialize};

/// What a directory file's metadata says about its content: when any of these differ from what the index kept, the
/// file is read again (`update_directory`). Size and modification time catch an edit; the change time catches an
/// edit that put the modification time back; device and inode catch a file replaced by another of the same size
/// and times. Times are nanoseconds since the Unix epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct FileStamp {
    pub(super) size: u64,
    pub(super) mtime_ns: i128,
    pub(super) ctime_ns: i128,
    pub(super) dev: u64,
    pub(super) ino: u64,
}
