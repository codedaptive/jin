use super::listing_id::listing_id;
use super::live_held::live_held;
use super::live_holders::LiveHolders;
use super::predicates::{all_eq, eq};
use super::sweep_sets::sweep_sets;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::listings_to_remove;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn prune_listings(
    store: &dyn RowStore, source: &str, holders: &LiveHolders, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let which = eq("inventory", "source", source);
    let listings: Vec<_> = store.query_projected("inventory", &["key", "time"], Some(&which), &[], None, None)
        .map_err(Db::kit)?.iter().map(|row| (text_of(row, "key"), int_of(row, "time"))).collect();
    let mut ids = BTreeMap::new();
    for (key, _) in &listings {
        ids.insert(key.clone(), listing_id(source, key)?);
    }
    let live = live_held(store, "listing", &ids.values().map(String::as_str).collect::<Vec<_>>(), holders, unread)?;
    let held = ids.iter().filter(|(_, id)| live.contains(*id)).map(|(key, _)| key.clone()).collect();
    let mut digests = BTreeSet::new();
    for key in listings_to_remove(&listings, &held) {
        let link = all_eq("input_links", &[("scope", "inventory"), ("owner", source), ("key", &key)]);
        for row in store.query("input_links", Some(&link), &[], None, None).map_err(Db::kit)? {
            digests.insert(text_of(&row, "digest"));
        }
        store.delete("input_links", &link).map_err(Db::kit)?;
        for table in ["inventory", "inventory_rows"] {
            store.delete(table, &all_eq(table, &[("source", source), ("key", &key)])).map_err(Db::kit)?;
        }
        store.delete("holds", &all_eq("holds", &[("what", "listing"), ("id", &ids[&key])])).map_err(Db::kit)?;
    }
    sweep_sets(store, digests)
}
