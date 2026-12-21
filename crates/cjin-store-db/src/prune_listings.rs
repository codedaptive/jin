use super::listing_id::listing_id;
use super::live_held::live_held;
use super::predicates::{all_eq, eq};
use super::sweep_sets::sweep_sets;
use super::CODES_PER_STEP;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::KEPT_CODES;
use std::collections::BTreeSet;

pub(super) fn prune_listings(
    store: &dyn RowStore, after: Option<&String>, again: bool,
    folders: &BTreeSet<String>, commits: &BTreeSet<String>,
) -> Result<Vec<String>, DbError> {
    let column = Column::new("inventory", "source");
    let which = after.map(|last| {
        let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
        compare(column.clone(), TypedValue::Text(last.clone()))
    });
    let order = [OrderClause::ascending(column)];
    let rows = store.query_projected("inventory", &["source"], which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(vec!["blocks".into()]) };
    let source = text_of(row, "source");
    let filter = eq("inventory", "source", &source);
    let mut keys: Vec<_> = store.query_projected("inventory", &["key", "time"], Some(&filter), &[], None, None)
        .map_err(Db::kit)?.iter().map(|row| (int_of(row, "time"), text_of(row, "key"))).collect();
    keys.sort_unstable();
    keys.truncate(keys.len().saturating_sub(KEPT_CODES));
    let candidates: Vec<_> = keys.into_iter().map(|(_, key)| (listing_id(&source, &key), key)).collect();
    let ids: Vec<_> = candidates.iter().map(|(id, _)| id.as_str()).collect();
    let held = live_held(store, "inventory", &ids, folders, commits)?;
    let mut expired = candidates.iter().filter(|(id, _)| !held.contains(id));
    let mut digests = BTreeSet::new();
    for (id, key) in expired.by_ref().take(CODES_PER_STEP) {
        remove_listing(store, &source, key, id, &mut digests)?;
    }
    sweep_sets(store, digests)?;
    let phase = if expired.next().is_some() { "listings-again" } else { "listings" };
    Ok(vec![phase.into(), source])
}

fn remove_listing(
    store: &dyn RowStore, source: &str, key: &str, id: &str, digests: &mut BTreeSet<String>,
) -> Result<(), DbError> {
    let link = all_eq("input_links", &[("scope", "inventory"), ("owner", source), ("key", key)]);
    for row in store.query("input_links", Some(&link), &[], None, None).map_err(Db::kit)? {
        digests.insert(text_of(&row, "digest"));
    }
    store.delete("input_links", &link).map_err(Db::kit)?;
    for table in ["inventory_rows", "inventory"] {
        store.delete(table, &all_eq(table, &[("source", source), ("key", key)])).map_err(Db::kit)?;
    }
    let hold = all_eq("holds", &[("what", "inventory"), ("id", id)]);
    store.delete("holds", &hold).map_err(Db::kit)?;
    Ok(())
}
