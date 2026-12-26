use crate::live_unread::live_unread;
use cjin_store::{Observation, Observed, StoredObservation};

pub(crate) fn read_observations<'a>(
    observed: Option<&'a Observed>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> Result<Vec<&'a Observation>, String> {
    match observed {
        Some(Observed::Read(rows)) => Ok(rows.iter().collect()),
        Some(Observed::Missing(h)) => {
            let cut = live_unread(&h.unread, record)?.into_iter().map(|row| row.0).max();
            Ok(h.readable.iter().filter(|row| Some(row.time) > cut).collect())
        }
        None => Ok(Vec::new()),
    }
}

#[cfg(test)]
#[path = "read_observations_tests.rs"]
mod tests;
