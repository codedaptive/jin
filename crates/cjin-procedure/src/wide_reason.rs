use cjin_ting::{NotYetWhy, TingError};

pub(crate) const TING: &str = "ting:";

pub(crate) fn wide_reason(error: &TingError) -> String {
    match error {
        TingError::NotFound => "Ting is not installed".into(),
        TingError::NoIndex(top) => format!("Ting has no index of {}", top.display()),
        TingError::NothingIndexedUnder(folder) => format!("Ting has nothing indexed under {folder}"),
        TingError::TooOld(v) => format!("Ting {v} is too old"),
        TingError::NotYet { folder, why } => match why {
            NotYetWhy::Building => format!("Ting is still building its index of {}", folder.display()),
            NotYetWhy::Queued(n) => format!("Ting has the index of {} queued at place {n}", folder.display()),
            NotYetWhy::Silent(seconds) => format!("Ting did not answer within {seconds} s about {}", folder.display()),
        },
        TingError::NotReady(reason) => reason.to_string(),
        TingError::Other(message) => message.clone(),
    }
}
