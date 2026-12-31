use cjin_store::{timed_unread, RecordTime, StoredObservation};

pub(crate) fn live_unread(
    unread: &[(String, String)],
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Vec<(RecordTime, String, String)>, String> {
    let mut live = Vec::new();
    for pair in unread {
        let read = record(&pair.0);
        if !matches!(read, Ok(None)) {
            live.extend(timed_unread(std::slice::from_ref(pair), |_| read.clone())?);
        }
    }
    Ok(live)
}

#[cfg(test)]
#[path = "live_unread_tests.rs"]
mod tests;
