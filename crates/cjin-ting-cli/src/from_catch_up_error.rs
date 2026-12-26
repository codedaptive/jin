use crate::catch_up_error::CatchUpError;
use cjin_ting::{NotReady, TingError};

impl From<CatchUpError> for TingError {
    fn from(error: CatchUpError) -> Self {
        match error {
            CatchUpError::Behind(text) => TingError::Other(text),
            CatchUpError::NotAsked => TingError::NotReady(NotReady::NotAsked),
            CatchUpError::Unchanged(error) => error,
        }
    }
}
