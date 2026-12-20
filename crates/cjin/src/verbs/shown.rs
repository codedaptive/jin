use super::missed::missed;
use super::shown_id::shown_id;
use cjin_store::Store;
use serde_json::json;

pub(super) fn shown(
    db: &(dyn Store + Sync),
    result: Option<&str>,
    json: bool,
    unusable: Option<&str>,
) -> Result<(String, Option<String>), String> {
    if let (Some(id), Some(reason)) = (result, unusable) {
        return missed(
            json,
            json!({"kind": "store-unusable", "reason": reason}),
            format!("the stored output of result {id} cannot be read: Jin cannot use its store ({reason})."),
        );
    }
    let Some(id) = result else {
        let text = db.findings()?.into_iter().filter_map(|(kind, message)| {
            if kind != "listing" {
                return Some(format!("{kind}: {message}\n"));
            }
            let mut parts = message.splitn(3, '\t');
            let (root, _, why) = (parts.next()?, parts.next()?, parts.next()?);
            (!why.is_empty()).then(|| format!("listing: the tests of {root} could not be listed: {why}\n"))
        }).collect();
        return Ok((text, None));
    };
    shown_id(id, json, db.observation_of(id), &|| db.output_for(id))
}
