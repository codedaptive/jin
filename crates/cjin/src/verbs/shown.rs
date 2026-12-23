use super::shown_id::shown_id;
use cjin_store::Store;

pub(super) fn shown(db: &(dyn Store + Sync), result: Option<&str>) -> Result<String, String> {
    match result {
        Some(id) => shown_id(id, db.observation_of(id), &|| db.output_for(id)),
        None => Ok(db.findings()?.into_iter().filter_map(|(kind, message)| {
            if kind != "listing" {
                return Some(format!("{kind}: {message}\n"));
            }
            let mut parts = message.splitn(3, '\t');
            let (root, _, why) = (parts.next()?, parts.next()?, parts.next()?);
            (!why.is_empty()).then(|| format!("listing: the tests of {root} could not be listed: {why}\n"))
        }).collect()),
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
