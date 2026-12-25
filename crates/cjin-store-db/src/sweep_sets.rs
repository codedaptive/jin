use super::linked::linked;
use super::live::live;
use super::set_cache::SetCache;
use super::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_rows::GROUP;
use std::collections::BTreeSet;

pub(super) fn sweep_sets(store: &dyn RowStore, mut digests: BTreeSet<String>) -> Result<(), DbError> {
    let mut cache = SetCache::default();
    while let Some(digest) = digests.pop_first() {
        if linked(store, &[&digest])? {
            continue;
        }
        let which = eq("input_sets", "digest", &digest);
        let rows = cache.rows(store, &digest)?.unwrap_or_default();
        store.delete("input_sets", &which).map_err(Db::kit)?;
        store.delete("input_members", &eq("input_members", "digest", &digest)).map_err(Db::kit)?;
        for row in rows.iter().filter(|r| r.kind == GROUP) {
            if live(store, row)? {
                continue;
            }
            let link = all_eq("input_links", &[("scope", "group"), ("owner", &row.name), ("key", &row.hash)]);
            for group in store.query("input_links", Some(&link), &[], Some(1), None).map_err(Db::kit)? {
                digests.insert(text_of(&group, "digest"));
                store.delete("input_links", &link).map_err(Db::kit)?;
            }
        }
    }
    Ok(())
}
