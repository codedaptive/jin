use super::held_results::held_results;
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use super::live_held::live_held;
use crate::calls::live_holders::LiveHolders;
use crate::observed::{decode_version_set, newest_time, output_rows, output_text, stored_result};
use crate::support::predicates::{eq, values};
use super::remove_code::remove_code;
use super::remove_results::remove_results;
use super::sweep_sets::sweep_sets;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_store::StoredResult;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::name_unreadable::name_unreadable;
use super::unread_version_set::unread_version_set;
use super::unreadable::Unreadable;
use super::unreadable_result::unreadable_result;

pub(super) const UNREADABLE_VERSIONS: &str = "its versions cannot be read";

type Observed = (Vec<StoredResult>, BTreeSet<i64>, HashMap<i64, StorageRow>, Vec<Unreadable>);

pub(crate) fn prune(
    store: &dyn RowStore, test: &str, judge: cjin_store::RemovalJudge<'_>,
    holders: &LiveHolders, limit: usize, tally: &mut crate::walk::Tally,
    unread: &mut Vec<Unmet>,
) -> Result<bool, DbError> {
    let which = eq("registrations", "test", test);
    let mut codes = Vec::new();
    for row in store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)? {
        match row.text_in("key", "code") {
            Ok(key) => codes.push((key.to_owned(), newest_time(&row))),
            Err(reason) => {
                let identity = ["test", "key"].map(|column| row.get(column).cloned());
                unread.push(unread_input("registrations", identity.into(), test, &reason));
            }
        }
    }
    let (results, text_ids, outputs, unreadable) = observations(store, test, unread)?;
    let ids: Vec<_> = results.iter().map(|r| r.id.as_str()).collect();
    let live = live_held(store, "result", &ids, holders, unread)?;
    let open = live_held(store, "result", &ids, &holders.calls_only(), unread)?;
    let held = held_results(store, test, unread)?;
    let (mut removed, mut unused, emptied) = cjin_store::to_remove(
        judge, test, &codes, &results, cjin_store::Standing { held: &held, live: &live, open: &open },
        |serial| Ok::<_, DbError>(judged_output(outputs.get(&serial))),
    )?;
    let deferred = unused.len() > limit;
    if deferred {
        let times: HashMap<_, _> = codes.into_iter().collect();
        let mut oldest: Vec<_> = unused.iter().collect();
        oldest.sort_by_key(|key| times.get(*key).copied());
        let later: BTreeSet<_> = oldest.into_iter().skip(limit).cloned().collect();
        unused.retain(|key| !later.contains(key));
        for result in &results {
            if !result.forgotten && later.contains(&result.key) {
                removed.remove(&result.serial);
            }
        }
    }
    name_unreadable(unreadable, test, &removed, unread);
    remove_results(store, &results, &text_ids, &removed, tally)?;
    for chunk in emptied.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
        let which = StoragePredicate::And(vec![
            among_ints("outputs", "serial", chunk),
            StoragePredicate::Neq(Column::new("outputs", "text"), TypedValue::Text(String::new())),
        ]);
        let cleared = store.update("outputs", values(&[("text", "")], &[]), &which).map_err(Db::kit)?;
        tally.outputs += u64::try_from(cleared).map_err(|e| DbError::Backend(e.to_string()))?;
    }
    let mut digests = BTreeMap::new();
    for key in unused {
        remove_code(store, test, &key, &mut digests, unread)?;
    }
    sweep_sets(store, digests, unread)?;
    Ok(deferred)
}

fn observations(store: &dyn RowStore, test: &str, unread: &mut Vec<Unmet>) -> Result<Observed, DbError> {
    let which = eq("observations", "test", test);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let ids: BTreeSet<_> = rows.iter().filter_map(|row| row.int_in("versions", "versions").ok())
        .filter(|&id| id != 0).collect();
    let mut made = HashMap::new();
    let mut result_builds = HashMap::new();
    for chunk in ids.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
        let which = among_ints("version_sets", "id", chunk);
        for row in store.query("version_sets", Some(&which), &[], None, None).map_err(Db::kit)? {
            let (runner, tools) = decode_version_set(&row);
            let root = row.text_in("root", "root");
            unread.extend(unread_version_set(&row, [runner.as_ref().err(), root.as_ref().err(), tools.as_ref().err()]));
            let Ok(id) = row.int_in("id", "id") else { continue };
            if matches!(runner, Ok("")) {
                result_builds.insert(id, tools);
                continue;
            }
            result_builds.insert(id, Ok(None));
            match (runner, root, tools) {
                (Ok(name), Ok(root), Ok(_)) => { made.insert(id, Some((name.to_owned(), root.to_owned()))); }
                (Ok(_), Err(_), _) => { made.insert(id, None); }
                _ => {}
            }
        }
    }
    let (rows, damaged): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.int_in("serial", "serial").is_ok());
    let outputs = output_rows(store, &rows)?;
    let unreadable = rows.iter().chain(&damaged).filter_map(|row| {
        let root_unreadable = row.int_in("versions", "versions").ok().and_then(|id| made.get(&id)) == Some(&None);
        let output = row.int_in("serial", "serial").ok().and_then(|serial| outputs.get(&serial));
        unreadable_result(row, &result_builds, root_unreadable, output)
    }).collect();
    let text_ids = rows.iter().filter(|row| matches!(row.get("id"), Some(TypedValue::Text(_))))
        .filter_map(|row| row.int_in("serial", "serial").ok()).collect();
    let results = rows.iter().filter_map(|row| {
        let serial = row.int_in("serial", "serial").ok()?;
        let versions = row.int_in("versions", "versions").ok();
        let set = versions.and_then(|id| made.get(&id));
        let key = set.cloned().flatten().zip(versions);
        let mut result = stored_result(row, serial, Some(&result_builds), outputs.get(&serial), key);
        if set == Some(&None) && !result.forgotten {
            result.unread.get_or_insert_with(|| UNREADABLE_VERSIONS.into());
        }
        Some(result)
    }).collect();
    Ok((results, text_ids, outputs, unreadable))
}

fn judged_output(output: Option<&StorageRow>) -> Result<Option<String>, String> {
    output.map(|row| output_text(Some(row)).map(String::from)).transpose()
}

#[cfg(test)]
#[path = "prune_tests.rs"]
mod tests;
