use cjin_ting::{NotReady, TingError};

pub fn ting_passed_over(error: &TingError, left_out: impl Fn(&str) -> bool) -> bool {
    match error {
        TingError::NotReady(NotReady::CutShort(_)) => true,
        TingError::NothingIndexedUnder(folder) => left_out(folder),
        _ => false,
    }
}

#[cfg(test)]
#[path = "ting_passed_over_tests.rs"]
mod tests;
