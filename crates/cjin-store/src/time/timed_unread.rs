use crate::{RecordTime, StoredObservation, Unusable};

pub fn timed_unread(
    unread: &[(String, String)],
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Vec<(RecordTime, String, String)>, String> {
    unread.iter().map(|(id, reason)| {
        let time = match record(id) {
            Ok(Some(row)) => row.time,
            Err(e) if Unusable::of(&e).is_some() => return Err(e),
            Ok(None) | Err(_) => RecordTime::Unreadable,
        };
        Ok((time, id.clone(), reason.clone()))
    }).collect()
}

#[cfg(test)]
#[path = "timed_unread_tests.rs"]
mod tests;
