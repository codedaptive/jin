use crate::reads::delete_receipt::delete_receipt;
use crate::calls::hold_row::hold_row;
use super::live_held::live_held;
use crate::calls::live_holders::LiveHolders;
use crate::calls::open_calls::open_calls;
use standing_links::standing_links;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::hold_times;
use std::collections::BTreeSet;
use std::time::SystemTime;

pub(crate) fn remove_standing_on(
    store: &dyn RowStore, tests: &[&str], own: Option<i64>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let mut doomed = BTreeSet::new();
    let mut next = Vec::new();
    for test in tests {
        next.extend(standing_links(store, "receipt_tests", "test", test, unread)?);
    }
    while let Some(id) = next.pop() {
        if !doomed.insert(id.clone()) {
            continue;
        }
        next.extend(standing_links(store, "receipt_children", "child", &id, unread)?);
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
            hold_row(store, "doomed", "", "receipt", id, unread)?;
        } else {
            delete_receipt(store, id)?;
        }
    }
    Ok(())
}

#[path = "standing_links.rs"]
pub(super) mod standing_links;
