use std::fmt;
use std::io;

/// Which side of `Store::stage_log_path` failed. The `io::Error` it returns wraps one, with the failed call's
/// `ErrorKind` and its Display alone, so `{error}` prints the OS text; read the side with
/// `error.get_ref().and_then(|error| error.downcast_ref::<StageLogError>())`.
#[derive(Debug)]
pub enum StageLogError {
    /// Opening or reading the log at the path given.
    Source(io::Error),
    /// Making the store's `tmp/`, or creating, writing or syncing the copy.
    Store(io::Error),
}

impl StageLogError {
    /// The `io::Error` that carries this side: the inner error's kind, this as its payload.
    pub(super) fn into_io_error(self) -> io::Error {
        let (StageLogError::Source(inner) | StageLogError::Store(inner)) = &self;
        io::Error::new(inner.kind(), self)
    }
}

impl fmt::Display for StageLogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (StageLogError::Source(inner) | StageLogError::Store(inner)) = self;
        inner.fmt(f)
    }
}

impl std::error::Error for StageLogError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        let (StageLogError::Source(inner) | StageLogError::Store(inner)) = self;
        Some(inner)
    }
}
