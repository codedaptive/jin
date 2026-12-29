use crate::RecordTime;

pub fn made_missing(newest: Option<RecordTime>, cutoff: Option<RecordTime>) -> bool {
    cutoff.is_some_and(|cutoff| newest.is_none_or(|time| time <= cutoff))
}

#[cfg(test)]
#[path = "made_missing_tests.rs"]
mod tests;
