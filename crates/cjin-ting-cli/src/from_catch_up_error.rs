use crate::catch_up_error::CatchUpError;
use cjin_ting::TingError;

impl From<CatchUpError> for TingError {
    fn from(error: CatchUpError) -> Self {
        match error {
            CatchUpError::Behind(text) => TingError::Other(text),
            CatchUpError::Unchanged(error) => error,
        }
    }
}
