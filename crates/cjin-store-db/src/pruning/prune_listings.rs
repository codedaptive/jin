use crate::calls::listing_id::listing_id;
use super::live_held::live_held;
use crate::calls::live_holders::LiveHolders;
use crate::support::predicates::{all_eq, eq};
use super::sweep_sets::sweep_sets;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, unread_stored, Unmet, LEFT_AS_IT_IS, PRUNE_REMOVED};
use crate::support::inventory_files::inventory_files;
use crate::support::owner_words::owner_words;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue::{self, Text}};
use ccsrv_db::{Db, DbError};
use cjin_store::listings_to_remove;
use std::collections::BTreeMap;

pub(crate) fn prune_listings(
    store: &dyn RowStore, source: &str, holders: &LiveHolders, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let which = eq("inventory", "source", source);
    let name = owner_words("inventory", source);
    let mut listings = Vec::new();
    let mut ids = BTreeMap::new();
    let mut damaged = Vec::new();
    let mut files = inventory_files(store, source, unread)?;
    for row in store.query_projected("inventory", &["source", "key", "time"], Some(&which), &[], None, None).map_err(Db::kit)? {
        let key = row.text_in("key", "key");
        let id = key.as_ref().ok().map(|key| listing_id(source, key)).transpose()?;
        let issue = key.as_ref().ok().and_then(|key| files.remove(*key)).and_then(Result::err);
        match (key, row.int_in("time", "time"), issue) {
            (Ok(key), Ok(time), None) => {
                ids.extend(id.map(|id| (key.to_owned(), id)));
                listings.push((key.to_owned(), time));
            }
            (key, time, issue) => {
                let reasons: Vec<_> = [key.err(), time.err(), issue].into_iter().flatten().collect();
                damaged.push((row.get("key").cloned(), id, reasons.join("; ")));
            }
        }
    }
    let known: Vec<_> = ids.values().chain(damaged.iter().filter_map(|(_, id, _)| id.as_ref())).map(String::as_str).collect();
    let live = live_held(store, "listing", &known, holders, unread)?;
    let held = ids.iter().filter(|(_, id)| live.contains(*id)).map(|(key, _)| key.clone()).collect();
    let mut digests = BTreeMap::new();
    for (key, id, reason) in damaged {
        let linked = id.as_ref().is_some_and(|id| live.contains(id));
        let removable = key.clone().filter(|_| !linked);
        let meaning = if removable.is_some() { PRUNE_REMOVED } else { LEFT_AS_IT_IS };
        unread.push(unread_stored("inventory", vec![Some(Text(source.into())), key], &name, meaning, &reason));
        if let Some(key) = removable {
            remove_listing(store, source, key, id.as_deref(), &name, &mut digests, unread)?;
        }
    }
    for key in listings_to_remove(&listings, &held) {
        remove_listing(store, source, Text(key.clone()), ids.get(&key).map(String::as_str), &name, &mut digests, unread)?;
    }
    sweep_sets(store, digests, unread)
}

fn remove_listing(
    store: &dyn RowStore, source: &str, key: TypedValue, id: Option<&str>, name: &str,
    digests: &mut BTreeMap<String, String>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let keyed = |table: &str, column: &str| StoragePredicate::Eq(Column::new(table, column), key.clone());
    let link = StoragePredicate::And(vec![
        all_eq("input_links", &[("scope", "inventory"), ("owner", source)]),
        keyed("input_links", "key"),
    ]);
    for row in store.query("input_links", Some(&link), &[], None, None).map_err(Db::kit)? {
        match row.text_in("digest", "digest") {
            Ok(digest) => { digests.insert(digest.to_owned(), name.to_owned()); }
            Err(reason) => {
                let identity = ["scope", "owner", "key"].map(|column| row.get(column).cloned());
                unread.push(unread_input("input_links", identity.into(), name, &reason));
            }
        }
    }
    store.delete("input_links", &link).map_err(Db::kit)?;
    for table in ["inventory", "inventory_rows", "inventory_files"] {
        let which = StoragePredicate::And(vec![eq(table, "source", source), keyed(table, "key")]);
        store.delete(table, &which).map_err(Db::kit)?;
    }
    if let Some(id) = id {
        store.delete("holds", &all_eq("holds", &[("what", "listing"), ("id", id)])).map_err(Db::kit)?;
    }
    Ok(())
}
