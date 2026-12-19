use cjin_ting::{NotReady, NotYetWhy, TingError};

pub(crate) const TING: &str = "ting:";

pub(crate) fn wide_reason(error: &TingError) -> String {
    match error {
        TingError::NotFound => "Ting is not installed".into(),
        TingError::NoIndex(top) => format!("Ting has no index of {}", top.display()),
        TingError::TooOld(v) => format!("Ting {v} is too old"),
        TingError::NotYet { folder, why } => match why {
            NotYetWhy::Building => format!("Ting is still building its index of {}", folder.display()),
            NotYetWhy::Queued(n) => format!("Ting has the index of {} queued at place {n}", folder.display()),
            NotYetWhy::Silent(seconds) => format!("Ting did not answer within {seconds} s about {}", folder.display()),
        },
        TingError::NotReady(reason) => not_ready_reason(reason),
        TingError::Other(message) => message.clone(),
    }
}

pub(crate) fn not_ready_reason(reason: &NotReady) -> String {
    match reason {
        NotReady::Missing => "Ting is not installed".into(),
        NotReady::TooOld(v) => format!("Ting {v} is too old"),
        NotReady::NoIndex => "Ting has no index of this folder".into(),
        _ => reason.to_string(),
    }
}
