use crate::{group_reasons::group_reasons, live_unread::live_unread};
use cjin_store::StoredObservation;

pub fn record_reasons(
    unread: &[(String, String)],
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Vec<Vec<String>>, String> {
    let mut timed = live_unread(unread, record)?;
    timed.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Ok(group_reasons(timed.into_iter().map(|(_, id, reason)| (id, reason))))
}

#[cfg(test)]
#[path = "record_reasons_tests.rs"]
mod tests;
