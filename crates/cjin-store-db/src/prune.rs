use super::inputs::{among, CHUNK};
use super::output_of::output_of;
use super::predicates::{all_eq, eq};
use super::sweep_sets::sweep_sets;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use std::collections::{BTreeSet, HashMap};

pub(super) fn prune(
    store: &dyn RowStore,
    held: &HashMap<String, BTreeSet<String>>,
    replaced: &[String],
    limit: Option<usize>,
    only: Option<&HashMap<String, BTreeSet<String>>>,
) -> Result<bool, DbError> {
    let mut deferred = false;
    let mut digests: BTreeSet<_> = replaced.iter().cloned().collect();
    for (test, pinned) in held {
        let which = eq("registrations", "test", test);
        let codes: Vec<_> = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?
            .iter().map(|row| (text_of(row, "key"), int_of(row, "time"))).collect();
        let which = eq("observations", "test", test);
        let results: Vec<_> = store.query("observations", Some(&which), &[], None, None).map_err(Db::kit)?
            .iter().map(|row| (text_of(row, "id"), text_of(row, "key"), text_of(row, "outcome"), int_of(row, "forgotten") != 0))
            .collect();
        let (mut removed, mut unused) = cjin_store::to_remove(&codes, &results, pinned, |id| {
            output_of(store, id).map(|r| r.unwrap_or_default())
        })?;
        if let Some(only) = only {
            let released = only.get(test.as_str()).cloned().unwrap_or_default();
            removed.retain(|id| released.contains(id));
            unused.retain(|key| {
                let mut on = results.iter().filter(|(_, at, _, _)| at == key).peekable();
                on.peek().is_some() && on.all(|(id, _, _, _)| removed.contains(id))
            });
        }
        if let Some(cap) = limit.filter(|&cap| unused.len() > cap) {
            let times: HashMap<_, _> = codes.into_iter().collect();
            let mut oldest: Vec<_> = unused.iter().collect();
            oldest.sort_by_key(|key| times.get(*key).copied());
            let later: BTreeSet<_> = oldest.into_iter().skip(cap).cloned().collect();
            unused.retain(|key| !later.contains(key));
            for (id, key, _, _) in &results {
                if later.contains(key) {
                    removed.remove(id);
                }
            }
            deferred = true;
        }
        let ids: Vec<_> = removed.iter().map(String::as_str).collect();
        for chunk in ids.chunks(CHUNK) {
            for table in ["observations", "outputs"] {
                store.delete(table, &among(table, "id", chunk)).map_err(Db::kit)?;
            }
        }
        for key in unused {
            remove_code(store, test, &key, &mut digests)?;
        }
    }
    sweep_sets(store, digests)?;
    Ok(deferred)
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
