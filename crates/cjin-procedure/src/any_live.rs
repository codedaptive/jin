use cjin_store::{Observation, Observed, StoredObservation};

pub(crate) fn any_live(
    observed: Option<&Observed>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
    record: impl Fn(&str) -> Result<Option<StoredObservation>, String>,
) -> bool {
    let live = |rows: &[Observation]| rows.iter().any(|row| !matches!(output(&row.id), Ok(None)));
    match observed {
        Some(Observed::Read(rows)) => live(rows),
        Some(Observed::Missing(h)) => {
            live(&h.readable) || h.unread.iter().any(|(id, _)| !matches!(record(id), Ok(None)))
        }
        None => false,
    }
}

#[cfg(test)]
#[path = "any_live_tests.rs"]
mod tests;
