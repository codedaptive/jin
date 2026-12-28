use super::inputs::{among, CHUNK};
use super::predicates::eq;
use super::standing::standing;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::HeldTest;
use std::collections::BTreeSet;

pub(super) fn held_results(store: &dyn RowStore, test: &str, unread: &mut Vec<Unmet>) -> Result<BTreeSet<String>, DbError> {
    let mut held = BTreeSet::new();
    let which = standing(store, "receipt_tests", "receipt", eq("receipt_tests", "test", test), unread)?;
    let links = store.query("receipt_tests", Some(&which), &[], None, None).map_err(Db::kit)?;
    let ids: Vec<_> = links.iter().map(|row| text_of(row, "receipt")).collect();
    for chunk in ids.chunks(CHUNK) {
        let ids: Vec<_> = chunk.iter().map(String::as_str).collect();
        let which = among("receipts", "id", &ids);
        for row in store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)? {
            let Ok(entries) = serde_json::from_str::<Vec<HeldTest>>(&text_of(&row, "tests")) else { continue };
            held.extend(entries.into_iter().filter(|entry| entry.test == test).map(|entry| entry.result));
        }
    }
    Ok(held)
}
