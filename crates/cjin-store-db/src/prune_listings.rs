use super::listing_id::listing_id;
use super::live_held::live_held;
use super::predicates::{all_eq, eq};
use super::sweep_sets::sweep_sets;
use super::CODES_PER_STEP;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::KEPT_CODES;
use std::collections::BTreeSet;

pub(super) fn prune_listings(
    store: &dyn RowStore, after: &[String], again: bool,
    folders: &BTreeSet<String>, commits: &BTreeSet<String>,
) -> Result<Vec<String>, DbError> {
    let (source, skipped) = match (again, after.first()) {
        (true, Some(source)) => (source.clone(), after.get(1).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0)),
        (_, last) => {
            let column = Column::new("inventory", "source");
            let which = last.map(|s| StoragePredicate::Gt(column.clone(), TypedValue::Text(s.clone())));
            let order = [OrderClause::ascending(column)];
            let rows = store.query_projected("inventory", &["source"], which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
            let Some(row) = rows.first() else { return Ok(vec!["blocks".into()]) };
            (text_of(row, "source"), 0)
        }
    };
    let filter = eq("inventory", "source", &source);
    let order = [
        OrderClause::descending(Column::new("inventory", "time")),
        OrderClause::ascending(Column::new("inventory", "key")),
    ];
    let page = store.query_projected(
        "inventory", &["key"], Some(&filter), &order, Some(CODES_PER_STEP), Some(KEPT_CODES.saturating_add(skipped)),
    ).map_err(Db::kit)?;
    let candidates: Vec<_> = page.iter().map(|row| {
        let key = text_of(row, "key");
        (listing_id(&source, &key), key)
    }).collect();
    let ids: Vec<_> = candidates.iter().map(|(id, _)| id.as_str()).collect();
    let held = live_held(store, "inventory", &ids, folders, commits)?;
    let mut digests = BTreeSet::new();
    for (id, key) in candidates.iter().filter(|(id, _)| !held.contains(id)) {
        remove_listing(store, &source, key, id, &mut digests)?;
    }
    sweep_sets(store, digests)?;
    if page.len() < CODES_PER_STEP {
        return Ok(vec!["listings".into(), source]);
    }
    Ok(vec!["listings-again".into(), source, (skipped + held.len()).to_string()])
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
