use super::delete_receipt::delete_receipt;
use super::hold_row::hold_row;
use super::live_held::live_held;
use super::live_holders::LiveHolders;
use super::open_calls::open_calls;
use super::predicates::eq;
use super::standing::standing;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::hold_times;
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(super) fn remove_standing_on(
    store: &dyn RowStore, tests: &[&str], own: Option<i64>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let mut doomed = BTreeSet::new();
    let mut next = Vec::new();
    for test in tests {
        let which = standing(store, "receipt_tests", "receipt", eq("receipt_tests", "test", test), unread)?;
        for row in store.query("receipt_tests", Some(&which), &[], None, None).map_err(Db::kit)? {
            next.push(text_of(&row, "receipt"));
        }
    }
    while let Some(id) = next.pop() {
        if !doomed.insert(id.clone()) {
            continue;
        }
        let which = standing(store, "receipt_children", "receipt", eq("receipt_children", "child", &id), unread)?;
        for row in store.query("receipt_children", Some(&which), &[], None, None).map_err(Db::kit)? {
            next.push(text_of(&row, "receipt"));
        }
    }
    if doomed.is_empty() {
        return Ok(());
    }
    let mut calls = open_calls(store, &hold_times(SystemTime::now()).1, unread)?;
    if let Some(own) = own {
        calls.remove(&own.to_string());
    }
    let ids: Vec<_> = doomed.iter().map(String::as_str).collect();
    let open = live_held(store, "receipt", &ids, &LiveHolders { calls, ..LiveHolders::default() }, unread)?;
    for id in &doomed {
        if open.contains(id) {
            hold_row(store, "doomed", "", "receipt", id)?;
        } else {
            delete_receipt(store, id)?;
        }
    }
    Ok(())
}
