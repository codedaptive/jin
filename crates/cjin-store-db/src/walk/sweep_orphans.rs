use crate::calls::unmet::Unmet;
use crate::support::among::among;
use crate::support::chunk::CHUNK;
use crate::support::owner_words::owner_words;
use crate::support::predicates::all_eq;
use crate::pruning::live::live;
use crate::pruning::sweep_sets::sweep_sets;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use cjin_rows::{Row, GROUP};
use std::collections::{BTreeMap, HashMap};

pub(super) fn sweep_orphans(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let digest = Column::new("input_sets", "digest");
    let which = after.first().map(|last| StoragePredicate::Gt(digest.clone(), TypedValue::Text(last.clone())));
    let order = [OrderClause::ascending(digest)];
    let sets = store.query_projected("input_sets", &["digest"], which.as_ref(), &order, Some(CHUNK), None).map_err(Db::kit)?;
    let digests: Vec<_> = sets.iter().map(|r| text_of(r, "digest")).collect();
    let Some(last) = digests.last() else { return Ok(None) };
    let next = (digests.len() == CHUNK).then(|| vec![last.clone()]);
    let which = among("input_links", "digest", &digests.iter().map(String::as_str).collect::<Vec<_>>());
    let mut links: HashMap<_, Vec<_>> = HashMap::new();
    for link in store.query_projected("input_links", &["digest", "scope", "owner", "key"], Some(&which), &[], None, None).map_err(Db::kit)? {
        links.entry(text_of(&link, "digest")).or_default().push(link);
    }
    let mut orphans = BTreeMap::new();
    for digest in digests {
        let mut kept = false;
        let mut name = None;
        for link in links.remove(&digest).unwrap_or_default() {
            let (owner, key) = (text_of(&link, "owner"), text_of(&link, "key"));
            if text_of(&link, "scope") != "group" || live(store, &Row::new(GROUP, &owner, &key), unread)? {
                kept = true;
            } else {
                name.get_or_insert_with(|| owner_words("group", &owner));
                store.delete("input_links", &all_eq("input_links", &[("scope", "group"), ("owner", &owner), ("key", &key)])).map_err(Db::kit)?;
            }
        }
        if !kept {
            orphans.insert(digest, name.unwrap_or_else(|| "?".into()));
        }
    }
    if !orphans.is_empty() {
        sweep_sets(store, orphans, unread)?;
    }
    Ok(next)
}
