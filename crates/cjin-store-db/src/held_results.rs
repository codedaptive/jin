use super::inputs::{among, CHUNK};
use super::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::HeldTest;
use std::collections::BTreeSet;

pub(super) fn held_results(store: &dyn RowStore, test: &str) -> Result<BTreeSet<String>, DbError> {
    let which = eq("receipt_tests", "test", test);
    let links = store.query("receipt_tests", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut held = BTreeSet::new();
    for chunk in links.chunks(CHUNK) {
        let ids: Vec<_> = chunk.iter().map(|row| text_of(row, "receipt")).collect();
        let ids: Vec<_> = ids.iter().map(String::as_str).collect();
        let which = among("receipts", "id", &ids);
        for row in store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)? {
            let tests: Vec<HeldTest> = serde_json::from_str(&text_of(&row, "tests"))
                .map_err(|e| DbError::Backend(e.to_string()))?;
            held.extend(tests.into_iter().filter(|entry| entry.test == test).map(|entry| entry.result));
        }
    }
    Ok(held)
}
