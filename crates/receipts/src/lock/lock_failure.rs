use std::io;

/// Which of the two run locks could not be taken (`take_run_locks`), with the error that stopped it.
#[derive(Debug)]
pub(crate) enum LockFailure {
    /// The folder's run lock (`Store::lock_path`).
    Folder(io::Error),
    /// The check's lock (`Store::check_lock_path`).
    Check(io::Error),
}

impl From<LockFailure> for io::Error {
    /// The inner error, unchanged, for a caller that does not ask which lock failed.
    fn from(failure: LockFailure) -> Self {
        match failure {
            LockFailure::Folder(error) | LockFailure::Check(error) => error,
        }
    }
}
