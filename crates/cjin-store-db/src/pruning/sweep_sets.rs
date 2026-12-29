use super::linked::linked;
use super::live::live;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::support::owner_words::owner_words;
use crate::support::predicates::{all_eq, eq};
use crate::support::set_cache::SetCache;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_rows::{old_startup_runner, Row, GROUP};
use std::collections::BTreeMap;

pub(crate) fn sweep_sets(
    store: &dyn RowStore, mut digests: BTreeMap<String, String>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let mut cache = SetCache::default();
    while let Some((digest, name)) = digests.pop_first() {
        if linked(store, &[&digest])? {
            continue;
        }
        let rows = cache.load(store, &digest, Some(&name), unread)?.unwrap_or_default();
        store.delete("input_sets", &eq("input_sets", "digest", &digest)).map_err(Db::kit)?;
        store.delete("input_members", &eq("input_members", "digest", &digest)).map_err(Db::kit)?;
        for row in rows.iter().filter(|r| r.kind == GROUP) {
            if !live(store, row, unread)? {
                unlink_group(store, row, &mut digests, unread)?;
            }
        }
    }
    Ok(())
}

fn unlink_group(
    store: &dyn RowStore, row: &Row, digests: &mut BTreeMap<String, String>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let link = all_eq("input_links", &[("scope", "group"), ("owner", &row.name), ("key", &row.hash)]);
    for group in store.query("input_links", Some(&link), &[], None, None).map_err(Db::kit)? {
        let name = owner_words("group", &row.name);
        let digest = group.text_in("digest", "digest");
        let reason = if old_startup_runner(&row.name).is_some() {
            Some("it is stored in a form this Jin cannot read")
        } else {
            digest.as_ref().err().map(String::as_str)
        };
        if let Some(reason) = reason {
            let identity = ["scope", "owner", "key"].map(|column| group.get(column).cloned());
            unread.push(unread_input("input_links", identity.into(), &name, reason));
        }
        if let Ok(digest) = digest {
            digests.entry(digest.to_owned()).or_insert(name);
        }
        store.delete("input_links", &link).map_err(Db::kit)?;
    }
    Ok(())
}
