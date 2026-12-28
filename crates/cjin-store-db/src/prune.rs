use super::held_results::held_results;
use super::inputs::{among_ints, CHUNK};
use super::live_held::live_held;
use super::live_holders::LiveHolders;
use super::observed::{newest_time, output_rows, output_text, sets_of, stored_result};
use super::predicates::{all_eq, eq, values};
use super::remove_results::remove_results;
use super::sweep_sets::sweep_sets;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::StoredResult;
use std::collections::{BTreeSet, HashMap};

type Observed = (Vec<StoredResult>, BTreeSet<i64>, HashMap<i64, StorageRow>);

pub(super) fn prune(
    store: &dyn RowStore, test: &str, judge: cjin_store::RemovalJudge<'_>,
    holders: &LiveHolders, limit: usize, tally: &mut super::walk::Tally,
    unread: &mut Vec<Unmet>,
) -> Result<bool, DbError> {
    let which = eq("registrations", "test", test);
    let codes: Vec<_> = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?
        .iter().map(|row| (text_of(row, "key"), newest_time(row))).collect();
    let (results, text_ids, outputs) = observations(store, test)?;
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
    remove_results(store, &results, &text_ids, &removed, tally)?;
    for chunk in emptied.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
        let which = StoragePredicate::And(vec![
            among_ints("outputs", "serial", chunk),
            StoragePredicate::Neq(Column::new("outputs", "text"), TypedValue::Text(String::new())),
        ]);
        let cleared = store.update("outputs", values(&[("text", "")], &[]), &which).map_err(Db::kit)?;
        tally.outputs += u64::try_from(cleared).map_err(|e| DbError::Backend(e.to_string()))?;
    }
    let mut digests = BTreeSet::new();
    for key in unused {
        remove_code(store, test, &key, &mut digests)?;
    }
    sweep_sets(store, digests)?;
    Ok(deferred)
}

fn observations(store: &dyn RowStore, test: &str) -> Result<Observed, DbError> {
    let which = eq("observations", "test", test);
    let rows = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?;
    let ids: BTreeSet<_> = rows.iter().map(|row| int_of(row, "versions")).filter(|&id| id != 0).collect();
    let mut made = HashMap::new();
    for chunk in ids.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
        let which = among_ints("version_sets", "id", chunk);
        for row in store.query("version_sets", Some(&which), &[], None, None).map_err(Db::kit)? {
            let runner = text_of(&row, "runner");
            if !runner.is_empty() {
                made.insert(int_of(&row, "id"), (runner, text_of(&row, "root")));
            }
        }
    }
    let sets = sets_of(store, &rows)?;
    let outputs = output_rows(store, &rows)?;
    let text_ids = rows.iter().filter(|row| matches!(row.get("id"), Some(TypedValue::Text(_))))
        .map(|row| int_of(row, "serial")).collect();
    let results = rows.iter().map(|row| {
        let versions = int_of(row, "versions");
        stored_result(row, Some(&sets), outputs.get(&int_of(row, "serial")), made.get(&versions).map(|key| (key.clone(), versions)))
    }).collect();
    Ok((results, text_ids, outputs))
}

fn remove_code(store: &dyn RowStore, test: &str, key: &str, digests: &mut BTreeSet<String>) -> Result<(), DbError> {
    let link = all_eq("input_links", &[("scope", "test"), ("owner", test), ("key", key)]);
    for row in store.query("input_links", Some(&link), &[], Some(1), None).map_err(Db::kit)? {
        digests.insert(text_of(&row, "digest"));
    }
    store.delete("input_links", &link).map_err(Db::kit)?;
    let code = [("test", test), ("key", key)];
    store.delete("registrations", &all_eq("registrations", &code)).map_err(Db::kit)?;
    let legacy = all_eq("registration_rows", &code);
    let rows = store.query("registration_rows", Some(&legacy), &[], None, None).map_err(Db::kit)?;
    for row in &rows {
        let path = all_eq("paths", &[
            ("kind", &text_of(row, "kind")), ("name", &text_of(row, "name")), ("hash", &text_of(row, "hash")), code[0], code[1],
        ]);
        store.delete("paths", &path).map_err(Db::kit)?;
    }
    if !rows.is_empty() {
        store.delete("registration_rows", &legacy).map_err(Db::kit)?;
    }
    Ok(())
}

fn judged_output(output: Option<&StorageRow>) -> Result<Option<String>, String> {
    output.map(|row| output_text(Some(row)).map(String::from)).transpose()
}

#[cfg(test)]
#[path = "prune_tests.rs"]
mod tests;
