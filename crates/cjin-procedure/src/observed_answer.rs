use crate::live_unread::live_unread;
use crate::stored_answer::stored_answer;
use crate::stored_result::StoredResult;
use cjin_store::{Observed, StoredObservation};

pub(crate) fn observed_answer(
    observed: Option<&Observed>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<StoredResult, String> {
    match observed {
        Some(Observed::Read(seen)) => stored_answer(seen, None, output),
        Some(Observed::Missing(h)) if h.unread.is_empty() && h.readable.is_empty() => Ok(StoredResult::Missing),
        Some(Observed::Missing(h)) => {
            let cut = live_unread(&h.unread, record)?.into_iter().map(|row| row.0).max();
            stored_answer(&h.readable, cut, output)
        }
        None => Ok(StoredResult::Nothing),
    }
}

#[cfg(test)]
#[path = "observed_answer_tests.rs"]
mod tests;
