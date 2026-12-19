use super::inputs::{among, CHUNK};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::HeldTest;
use std::collections::{BTreeSet, HashMap, HashSet};

pub(super) fn held_results(
    store: &dyn RowStore,
    tests: &[&str],
) -> Result<HashMap<String, BTreeSet<String>>, DbError> {
    let mut held: HashMap<_, _> = tests.iter().map(|&test| (test.to_owned(), BTreeSet::new())).collect();
    let mut ids = HashSet::new();
    for chunk in tests.chunks(CHUNK) {
        let which = among("receipt_tests", "test", chunk);
        let links = store.query("receipt_tests", Some(&which), &[], None, None).map_err(Db::kit)?;
        ids.extend(links.iter().map(|row| text_of(row, "receipt")));
    }
    let ids: Vec<_> = ids.iter().map(String::as_str).collect();
    for chunk in ids.chunks(CHUNK) {
        let which = among("receipts", "id", chunk);
        for row in store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)? {
            let Ok(entries) = serde_json::from_str::<Vec<HeldTest>>(&text_of(&row, "tests")) else { continue };
            for entry in entries {
                if let Some(results) = held.get_mut(&entry.test) {
                    results.insert(entry.result);
                }
            }
        }
    }
    Ok(held)
}
