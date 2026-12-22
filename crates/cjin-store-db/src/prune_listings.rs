use super::predicates::{all_eq, eq};
use super::sweep_sets::sweep_sets;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_store::listings_to_remove;
use std::collections::BTreeSet;

pub(super) fn prune_listings(store: &dyn RowStore, source: &str) -> Result<(), DbError> {
    let which = eq("inventory", "source", source);
    let listings: Vec<_> = store.query_projected("inventory", &["key", "time"], Some(&which), &[], None, None)
        .map_err(Db::kit)?.iter().map(|row| (text_of(row, "key"), int_of(row, "time"))).collect();
    let mut digests = BTreeSet::new();
    for key in listings_to_remove(&listings) {
        let link = all_eq("input_links", &[("scope", "inventory"), ("owner", source), ("key", &key)]);
        for row in store.query("input_links", Some(&link), &[], None, None).map_err(Db::kit)? {
            digests.insert(text_of(&row, "digest"));
        }
        store.delete("input_links", &link).map_err(Db::kit)?;
        for table in ["inventory", "inventory_rows"] {
            store.delete(table, &all_eq(table, &[("source", source), ("key", &key)])).map_err(Db::kit)?;
        }
    }
    sweep_sets(store, digests)
}
