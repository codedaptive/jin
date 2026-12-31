use crate::{NotReady, NotYetWhy, TingError};
use std::time::Duration;

impl NotReady {
    pub fn from_error(error: TingError, bound: Duration) -> NotReady {
        match error {
            TingError::NotFound => NotReady::Missing,
            TingError::NoIndex(_) => NotReady::NoIndex,
            TingError::NothingIndexedUnder(_) => NotReady::Failed(error.to_string()),
            TingError::TooOld(version) => NotReady::TooOld(version),
            TingError::NotYet { why: NotYetWhy::Silent(_), .. } => NotReady::Silent(bound.as_secs()),
            TingError::NotYet { why, .. } => NotReady::NotYet(why),
            TingError::NotReady(reason) => reason,
            TingError::Stopped(kind, text) => NotReady::Stopped(kind, text, None),
            TingError::Other(message) => NotReady::Failed(message),
        }
    }
}
