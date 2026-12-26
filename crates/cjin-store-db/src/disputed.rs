use super::observed::{cleared, stored_result};
use super::output_of::output_of;
use super::predicates::{all_eq, eq};
use super::standing::standing;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{classify_outcome, flag_unknown, Receipt, StoredOutcome, REFUSED_RECEIPT};

pub(super) fn disputed(store: &dyn RowStore, receipt: &Receipt) -> Result<Option<String>, DbError> {
    for held in &receipt.tests {
        let found = store.query("observations", Some(&eq("observations", "id", &held.result)), &[], Some(1), None).map_err(Db::kit)?;
        let Some(result) = found.first() else { continue };
        let same = all_eq("observations", &[("test", &held.test), ("key", &text_of(result, "key"))]);
        let beside = store.query("observations", Some(&same), &[], None, None).map_err(Db::kit)?;
        for o in beside.iter().filter(|o| !cleared(o) && !flag_unknown(&stored_result(o, None, None))) {
            let outcome = text_of(o, "outcome");
            if outcome == "pass" {
                continue;
            }
            let Ok(output) = output_of(store, &text_of(o, "id"))? else { continue };
            if classify_outcome(outcome, || Ok::<_, DbError>(output))? != StoredOutcome::Skip {
                return Ok(Some(format!("{REFUSED_RECEIPT}{} is disputed: a run of the same code did not pass.", held.test)));
            }
        }
    }
    for child in &receipt.children {
        let which = standing(store, "receipts", "id", eq("receipts", "id", child))?;
        if store.count("receipts", Some(&which)).map_err(Db::kit)? == 0 {
            return Ok(Some(format!("{REFUSED_RECEIPT}the receipt below it, {}, no longer holds.", &child[..child.len().min(12)])));
        }
    }
    Ok(None)
}
