use super::observed::{cleared, output_rows, output_text, stored_result};
use super::predicates::{all_eq, eq};
use super::standing::standing;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{classify_outcome, flag_unknown, test_kind, Receipt, RunnerKinds, StoredOutcome, REFUSED_RECEIPT};

pub(super) fn disputed(
    store: &dyn RowStore, receipt: &Receipt, kinds: &RunnerKinds, unread: &mut Vec<Unmet>,
) -> Result<Option<String>, DbError> {
    for held in &receipt.tests {
        let found = store.query("observations", Some(&eq("observations", "id", &held.result)), &[], Some(1), None).map_err(Db::kit)?;
        let Some(result) = found.first() else { continue };
        let same = all_eq("observations", &[("test", &held.test), ("key", &text_of(result, "key"))]);
        let mut beside = store.query("observations", Some(&same), &[], None, None).map_err(Db::kit)?;
        beside.retain(|o| !cleared(o) && text_of(o, "outcome") != "pass");
        let outputs = output_rows(store, &beside)?;
        let kind = test_kind(kinds, &held.test);
        for o in &beside {
            let output = outputs.get(&int_of(o, "serial"));
            if flag_unknown(&stored_result(o, None, output, None)) {
                continue;
            }
            let Ok(output) = output_text(output) else { continue };
            if classify_outcome(kind, text_of(o, "outcome"), &held.test, || Ok::<_, DbError>([output]))? != StoredOutcome::Skip {
                return Ok(Some(format!("{REFUSED_RECEIPT}{} is disputed: a run of the same code did not pass.", held.test)));
            }
        }
    }
    for child in &receipt.children {
        let which = standing(store, "receipts", "id", eq("receipts", "id", child), unread)?;
        if store.count("receipts", Some(&which)).map_err(Db::kit)? == 0 {
            return Ok(Some(format!("{REFUSED_RECEIPT}the receipt below it, {}, no longer holds.", &child[..child.len().min(12)])));
        }
    }
    Ok(None)
}
