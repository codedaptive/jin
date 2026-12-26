use crate::{NotReady, TingError};

impl From<NotReady> for TingError {
    fn from(reason: NotReady) -> Self {
        match reason {
            NotReady::Stopped(kind, text) => TingError::Stopped(kind, text),
            reason => TingError::NotReady(reason),
        }
    }
}
