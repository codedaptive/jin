use cjin_store::{Store, StoredOutcome};

pub(super) fn shown(db: &(dyn Store + Sync), result: Option<&str>, json: bool, unusable: Option<&str>) -> Result<String, String> {
    if let (Some(id), Some(reason)) = (result, unusable) {
        return Err(format!("the stored output of result {id} cannot be read: Jin cannot use its store ({reason})."));
    }
    let Some(id) = result else {
        return Ok(db.findings()?.into_iter().filter_map(|(kind, message)| {
            if kind != "listing" {
                return Some(format!("{kind}: {message}\n"));
            }
            let mut parts = message.splitn(3, '\t');
            let (root, _, why) = (parts.next()?, parts.next()?, parts.next()?);
            (!why.is_empty()).then(|| format!("listing: the tests of {root} could not be listed: {why}\n"))
        }).collect());
    };
    let seen = super::observation_read::observation_read(id, db.observation_of(id))?;
    match (json, &seen.outcome) {
        (true, StoredOutcome::Result(_) | StoredOutcome::Skip) => Ok(super::observation_json::observation_json(&seen)),
        (false, StoredOutcome::Result(_)) => super::stored_output::stored_output(id, db.output_for(id)),
        (false, StoredOutcome::Skip) => Ok(format!("{id} is a skip of {}: the test did not run, so it has no result.\n", seen.test)),
    }
}
