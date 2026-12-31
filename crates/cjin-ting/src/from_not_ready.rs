use crate::{NotReady, StopKind, TingError};

impl From<NotReady> for TingError {
    fn from(reason: NotReady) -> Self {
        match reason {
            NotReady::Stopped(StopKind::Told, text, _) => TingError::Stopped(StopKind::Told, text),
            reason => TingError::NotReady(reason),
        }
    }
}
