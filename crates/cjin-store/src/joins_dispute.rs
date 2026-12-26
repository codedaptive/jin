use crate::flag_unknown::flag_unknown;
use crate::known_outcome::known_outcome;
use crate::StoredResult;

pub(crate) fn joins_dispute(result: &StoredResult) -> bool {
    !result.forgotten && (result.unread.is_none()
        || (!result.key.is_empty() && !flag_unknown(result) && known_outcome(&result.outcome)))
}

#[cfg(test)]
#[path = "joins_dispute_tests.rs"]
mod tests;
