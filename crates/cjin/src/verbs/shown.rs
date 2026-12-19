use cjin_store::Store;

pub(super) fn shown(db: &(dyn Store + Sync), result: Option<&str>, unusable: Option<&str>) -> Result<String, String> {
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
    super::stored_output::stored_output(id, db.output_for(id))
}
