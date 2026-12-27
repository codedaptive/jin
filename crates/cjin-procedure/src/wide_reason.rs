use crate::ting_wait_line::ting_wait_line;
use cjin_ting::{NotReady, NotYetWhy, StopKind, TingError};
use std::path::Path;

pub(crate) const TING: &str = "ting:";

pub(crate) fn wide_reason(error: &TingError, top: &Path) -> String {
    match error {
        TingError::NotFound => "Ting is not installed".into(),
        TingError::NoIndex(folder) => format!("Ting has no index of {}", folder.display()),
        TingError::NothingIndexedUnder(folder) => format!("Ting has nothing indexed under {folder}"),
        TingError::TooOld(v) => format!("Ting {v} is too old"),
        TingError::NotYet { folder, why } => match why {
            NotYetWhy::Building => format!("Ting is still building its index of {}", folder.display()),
            NotYetWhy::Queued(n) => format!("Ting has the index of {} queued at place {n}", folder.display()),
            NotYetWhy::Silent(seconds) => format!("Ting did not answer within {seconds} s about {}", folder.display()),
        },
        TingError::NotReady(NotReady::Stopped(StopKind::Bound, _, state)) => ting_wait_line(top, state.as_deref()),
        TingError::NotReady(NotReady::Stopped(StopKind::Told, text, _)) | TingError::Stopped(_, text) => text.clone(),
        TingError::NotReady(reason) => reason.to_string(),
        TingError::Other(message) => message.clone(),
    }
}
