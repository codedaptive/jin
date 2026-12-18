use cjin_ting::{NotYetWhy, TingError};

pub(crate) const TING: &str = "ting:";

pub(crate) fn wide_reason(error: &TingError) -> String {
    match error {
        TingError::NotFound => "Ting is not installed".into(),
        TingError::NoIndex(top) => format!("Ting has no index of {}", top.display()),
        TingError::TooOld(v) => format!("Ting {v} is too old"),
        TingError::NotYet { folder, why } => match why {
            NotYetWhy::Building => format!("Ting is still building its index of {}", folder.display()),
            NotYetWhy::Queued(n) => format!("Ting has the index of {} queued at place {n}", folder.display()),
            NotYetWhy::Silent => format!("Ting did not answer about {} within its bound", folder.display()),
        },
        TingError::NotReady(reason) => reason.to_string(),
        TingError::Other(message) => message.clone(),
    }
}
