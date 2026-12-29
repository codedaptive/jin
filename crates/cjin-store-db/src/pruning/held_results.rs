use crate::support::among::among;
use crate::support::chunk::CHUNK;
use crate::support::predicates::eq;
use crate::reads::normalize_caller_env::normalize_caller_env;
use crate::reads::receipt_of::receipt_of;
use crate::reads::standing::standing;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::{BTreeSet, HashMap};

pub(super) fn held_results(store: &dyn RowStore, test: &str, unread: &mut Vec<Unmet>) -> Result<BTreeSet<String>, DbError> {
    let mut held = BTreeSet::new();
    let which = standing(store, "receipt_tests", "receipt", eq("receipt_tests", "test", test), unread)?;
    let links = store.query("receipt_tests", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut ids = Vec::new();
    for link in &links {
        match link.text_in("receipt", "id") {
            Ok(id) => ids.push(id),
            Err(reason) => unread.push(unread_receipt(link, "receipt", &reason)),
        }
    }
    for chunk in ids.chunks(CHUNK) {
        let which = among("receipt_states", "id", chunk);
        let states: HashMap<_, _> = store.query("receipt_states", Some(&which), &[], None, None).map_err(Db::kit)?
            .into_iter().filter_map(|state| Some((state.text_in("id", "id").ok()?.to_owned(), state))).collect();
        let which = among("receipt_caller_env", "receipt", chunk);
        let mut stored = store.query("receipt_caller_env", Some(&which), &[], None, None).map_err(Db::kit)?;
        normalize_caller_env(store, &mut stored, true, unread)?;
        let mut env = HashMap::<String, Vec<_>>::new();
        for row in stored {
            if let Ok(id) = row.text_in("receipt", "id") {
                env.entry(id.to_owned()).or_default().push(row);
            }
        }
        let which = among("receipts", "id", chunk);
        for row in store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)? {
            let id = row.text_in("id", "id").ok();
            let receipt = id.and_then(|id| states.get(id))
                .ok_or_else(|| "it has no file states".to_owned())
                .and_then(|state| receipt_of(&row, state));
            let metadata = Database::read_receipt_metadata(id.and_then(|id| env.remove(id)).unwrap_or_default());
            match (receipt, metadata) {
                (Ok(receipt), Ok(_)) => held.extend(receipt.tests.into_iter().filter(|entry| entry.test == test).map(|entry| entry.result)),
                (receipt, metadata) => {
                    let reason = [receipt.err(), metadata.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
                    unread.push(unread_receipt(&row, "id", &reason));
                }
            }
        }
    }
    Ok(held)
}

#[cfg(test)]
#[path = "held_results_tests.rs"]
mod tests;
