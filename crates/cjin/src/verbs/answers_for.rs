use super::test_answers::test_answers;
use crate::store_call::StoreCall;
use cjin_rows::Reason;
use cjin_store::{RecordTime, Store};
use std::collections::BTreeMap;

#[allow(clippy::type_complexity)]
pub(super) fn answers_for(
    db: &(dyn Store + Sync),
    call: &StoreCall,
    test: &str,
    keys: Vec<&str>,
) -> Result<BTreeMap<String, (Option<(RecordTime, String, String, Option<Reason>)>, String)>, String> {
    let one = [test.to_owned()];
    let found = test_answers(
        test, keys, &db.observations_of(&one)?,
        |id| db.output_for(id), |id| db.observation_of(id), || db.registrations_of(&one),
    )?;
    let keyed = found.iter().filter(|(key, _)| !key.is_empty()).map(|(_, answer)| answer);
    for (_, why) in keyed.chain(found.get("")).filter(|(_, why)| !why.is_empty()) {
        call.newest_missing(test, why);
    }
    Ok(found)
}
