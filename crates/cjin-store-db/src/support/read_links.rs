use super::link_identity::link_identity;
use super::links::Link;
use super::predicates::all_eq;
use super::registered_keys::registered_keys;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn read_links(
    store: &dyn RowStore, scope: &str, owner: &str, key: Option<&str>,
) -> Result<(Vec<Link>, Vec<Unmet>), DbError> {
    let which = all_eq("input_links", &[("scope", scope), ("owner", owner)]);
    let found = store.query("input_links", Some(&which), &[], None, None).map_err(Db::kit)?;
    let keyless = key.is_none() && scope == "test" && found.iter().any(|row| row.text_in("key", "key").is_err());
    let registered = if keyless { registered_keys(store, owner)? } else { BTreeSet::new() };
    let mut links = BTreeMap::<String, Option<String>>::new();
    let mut unread = Vec::new();
    for row in found.iter().filter(|row| {
        key.zip(row.text_in("key", "key").ok()).is_none_or(|(wanted, held)| wanted == held)
    }) {
        let (_, _, row_key, digest, damage) = link_identity(row)?;
        unread.extend(damage);
        let missing = match (row_key, key) {
            (Some(one), _) => vec![one],
            (None, Some(wanted)) => vec![wanted.to_owned()],
            (None, None) => registered.iter().cloned().collect(),
        };
        for one in missing {
            let known = links.entry(one).or_default();
            if digest.is_some() {
                known.clone_from(&digest);
            }
        }
    }
    Ok((links.into_iter().map(|(key, digest)| (owner.to_owned(), key, digest)).collect(), unread))
}

#[cfg(test)]
#[path = "read_links_tests.rs"]
mod tests;
