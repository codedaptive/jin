use super::held_results::held_results;
use super::inputs::{among, among_ints, CHUNK};
use super::live_held::live_held;
use super::live_holders::LiveHolders;
use super::observed::{decode, newest_time, sets_of};
use super::output_of::output_of;
use super::predicates::{all_eq, eq, values};
use super::sweep_sets::sweep_sets;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::{StoredResult, UNREADABLE_KEY};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(super) fn prune(
    store: &dyn RowStore, test: &str, current: &BTreeMap<(String, String), i64>,
    holders: &LiveHolders, limit: usize, tally: &mut super::walk::Tally,
) -> Result<bool, DbError> {
    let which = eq("registrations", "test", test);
    let codes: Vec<_> = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?
        .iter().map(|row| (text_of(row, "key"), newest_time(row))).collect();
    let results = observations(store, test)?;
    let ids: Vec<_> = results.iter().map(|r| r.id.as_str()).collect();
    let live = live_held(store, "result", &ids, holders)?;
    let open = live_held(store, "result", &ids, &holders.calls_only())?;
    let held = held_results(store, test)?;
    let (mut removed, mut unused, emptied) = cjin_store::to_remove(
        &codes, &results, current, &held, &live, &open, |id| output_of(store, id),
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
                removed.remove(&result.id);
            }
        }
    }
    let ids: Vec<_> = removed.iter().map(String::as_str).collect();
    for chunk in ids.chunks(CHUNK) {
        for (table, count) in [("observations", &mut tally.results), ("outputs", &mut tally.outputs)] {
            let deleted = store.delete(table, &among(table, "id", chunk)).map_err(Db::kit)?;
            *count += u64::try_from(deleted).map_err(|e| DbError::Backend(e.to_string()))?;
        }
        let which = StoragePredicate::And(vec![eq("holds", "what", "result"), among("holds", "id", chunk)]);
        store.delete("holds", &which).map_err(Db::kit)?;
    }
    for chunk in emptied.iter().map(String::as_str).collect::<Vec<_>>().chunks(CHUNK) {
        let which = StoragePredicate::And(vec![
            among("outputs", "id", chunk),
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

fn observations(store: &dyn RowStore, test: &str) -> Result<Vec<StoredResult>, DbError> {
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
    Ok(rows.iter().map(|row| {
        let id = int_of(row, "versions");
        let forgotten = matches!(row.get("forgotten"), Some(TypedValue::Int(flag)) if *flag != 0);
        let unread = match row.get("key") {
            _ if forgotten => None,
            Some(TypedValue::Text(_)) => decode(row, Some(&sets)).err(),
            _ => Some(UNREADABLE_KEY.into()),
        };
        StoredResult {
            id: text_of(row, "id"), key: text_of(row, "key"), outcome: text_of(row, "outcome"), forgotten,
            made: made.get(&id).map(|key| (key.clone(), id)),
            time: newest_time(row), unread,
        }
    }).collect())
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
