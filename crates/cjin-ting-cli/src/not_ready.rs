use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::time::Duration;

pub(crate) fn not_ready(error: TingError, bound: Duration) -> NotReady {
    match error {
        TingError::NotFound => NotReady::Missing,
        TingError::NoIndex(_) => NotReady::NoIndex,
        TingError::TooOld(version) => NotReady::TooOld(version),
        TingError::NotYet { why: NotYetWhy::Silent, .. } => NotReady::Silent(bound.as_secs()),
        TingError::NotYet { why, .. } => NotReady::NotYet(why),
        TingError::NotReady(reason) => reason,
        TingError::Other(message) => NotReady::Failed(message),
    }
}
