use cjin_ting::{NotReady, TingError};
use std::collections::BTreeMap;

pub fn ting_failed_name<T>(answers: &BTreeMap<String, Result<T, NotReady>>) -> Option<TingError> {
    answers.values().find_map(|answer| match answer {
        Ok(_) | Err(NotReady::CutShort(_)) => None,
        Err(reason) => Some(TingError::NotReady(reason.clone())),
    })
}

#[cfg(test)]
#[path = "ting_failed_name_tests.rs"]
mod tests;
