use crate::failing::failing;
use crate::holds::broken;
use crate::no_receipt::NO_RECEIPT;
use crate::scope::Scope;
use crate::World;
use cjin_discovery::MissingStore;
use cjin_runner::RunFault;

pub(crate) fn check_one(
    world: &World, missing: &MissingStore, scope: &Scope, id: &str, word: &str, receipt: Option<&cjin_store::Receipt>,
    now: &std::collections::BTreeMap<String, String>, unsettled: &std::collections::BTreeSet<String>,
) -> Result<(Option<String>, Vec<String>), RunFault> {
    let Some(receipt) = receipt else {
        return Ok((Some(NO_RECEIPT.into()), Vec::new()));
    };
    world.rows.outside_fault().map_or(Ok(()), Err)?;
    if let Some(why) = broken(world, missing, receipt)?.or_else(|| {
        let left = crate::left_by::left_by(receipt, now);
        (!left.is_empty()).then(|| format!("left out tests in {}", left.join(", ")))
    }) {
        return Ok((Some(format!(": its receipt no longer holds ({why})")), Vec::new()));
    }
    let changed = scope.changed.get(&(id.to_owned(), word.to_owned())).cloned().unwrap_or_default();
    let (failed, unread) = failing(world, scope, id, word, &changed, unsettled)?;
    let why = failed.first().map(|(test, outcome)| {
        let more = cjin_cases::and_more(&failed, 1).map_or_else(String::new, |m| format!(" {m}"));
        format!(": {test}{more} has a stored {outcome} for the code now")
    });
    let why = match why {
        Some(text) if !receipt.complete => Some(format!(
            "{text}; its receipt {} is partial: it holds {} tests; the rest are not proven",
            &receipt.id()[..12], receipt.tests.len(),
        )),
        why => why,
    };
    Ok((why, crate::missing_record_lines::missing_record_lines(id, &failed, &unread)))
}
