use crate::{StoredResult, UNREADABLE_FORGOTTEN};

pub(crate) fn flag_unknown(result: &StoredResult) -> bool {
    !result.forgotten && result.unread.as_deref() == Some(UNREADABLE_FORGOTTEN)
}

#[cfg(test)]
#[path = "flag_unknown_tests.rs"]
mod tests;
