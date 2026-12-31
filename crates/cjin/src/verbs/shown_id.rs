use super::missed::missed;
use super::observation_json::observation_json;
use super::observation_read::observation_read;
use super::stored_output::stored_output;
use cjin_store::{StoredObservation, StoredOutcome};

pub(super) fn shown_id(
    id: &str,
    json: bool,
    read: Result<Option<StoredObservation>, String>,
    output: &dyn Fn() -> Result<Option<String>, String>,
) -> Result<(String, Option<String>), String> {
    let seen = match observation_read(id, read)? {
        Ok(s) => s,
        Err((object, fault)) => return missed(json, object, fault),
    };
    match (json, &seen.outcome) {
        (_, StoredOutcome::Damaged(reason)) => missed(
            json,
            observation_json(&seen),
            format!("the record {id} of {} is missing: {reason}.", seen.test),
        ),
        (true, StoredOutcome::Result(_) | StoredOutcome::Skip) => Ok((format!("{}\n", observation_json(&seen)), None)),
        (false, StoredOutcome::Result(_)) => stored_output(id, output()).map(|text| (text, None)),
        (false, StoredOutcome::Skip) => Ok((
            format!("{id} is a skip of {}: the test did not run, so it has no result.\n", seen.test),
            None,
        )),
    }
}
