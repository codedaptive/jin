use super::delete_receipt::delete_receipt;
use super::predicates::{all_eq, eq};
use super::prune::prune;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{receipts_to_remove, HeldTest};
use std::collections::{BTreeSet, HashMap};

pub(super) fn prune_receipts(store: &dyn RowStore, node: &str, level: &str) -> Result<(), DbError> {
    let scope = [("node", node), ("level", level)];
    let which = all_eq("receipt_states", &scope);
    let sequences: HashMap<_, _> = store.query("receipt_states", Some(&which), &[], None, None).map_err(Db::kit)?
        .iter().map(|row| (text_of(row, "id"), int_of(row, "sequence"))).collect();
    let which = all_eq("receipts", &scope);
    let rows = store.query("receipts", Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut receipts = Vec::new();
    let mut relied_on = BTreeSet::new();
    for row in &rows {
        let id = text_of(row, "id");
        let which = eq("receipt_children", "child", &id);
        if !store.query("receipt_children", Some(&which), &[], Some(1), None).map_err(Db::kit)?.is_empty() {
            relied_on.insert(id.clone());
        }
        let sequence = sequences.get(&id).ok_or_else(|| DbError::Backend(format!("missing receipt state {id}")))?;
        receipts.push((id, text_of(row, "code"), *sequence));
    }
    let removed = receipts_to_remove(&receipts, &relied_on);
    let mut tests = BTreeSet::new();
    for (row, (id, _, _)) in rows.iter().zip(receipts) {
        if removed.contains(&id) {
            let held: Vec<HeldTest> = serde_json::from_str(&text_of(row, "tests"))
                .map_err(|e| DbError::Backend(e.to_string()))?;
            tests.extend(held.into_iter().map(|entry| entry.test));
            delete_receipt(store, &id)?;
        }
    }
    prune(store, &tests.iter().map(String::as_str).collect::<Vec<_>>(), &[])
}
