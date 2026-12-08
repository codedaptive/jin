use std::fs::File;

/// A lock taken by `acquire_lock`, held. The `flock` belongs to the open file, so it is released when this is dropped
/// and by the system when the process dies, however it dies.
#[derive(Debug)]
pub struct RunLock {
    /// Never read: it is held only so that dropping the lock closes the file.
    pub(super) _file: File,
}
