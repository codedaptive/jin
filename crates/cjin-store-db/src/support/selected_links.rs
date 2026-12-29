use super::Candidates;
use crate::calls::unmet::Unmet;
use crate::support::{among::among, chunk::CHUNK, link_identity::link_identity, predicates::eq};
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use std::collections::{BTreeMap, HashMap, HashSet};

type SelectedLink = ((String, String), Option<String>);

pub(super) fn selected_links(
    store: &dyn RowStore, best: &HashMap<String, Candidates>,
) -> Result<(Vec<SelectedLink>, Vec<Unmet>), DbError> {
    let mut missing: BTreeMap<&str, HashSet<&str>> = best.iter()
        .map(|(test, (_, keys))| (test.as_str(), keys.iter().map(String::as_str).collect()))
        .collect();
    let owners: Vec<_> = missing.keys().copied().collect();
    let columns = ["scope", "owner", "key", "digest"];
    let mut selected = Vec::new();
    let mut unread = Vec::new();
    for chunk in owners.chunks(CHUNK) {
        let which = StoragePredicate::And(vec![
            eq("input_links", "scope", "test"),
            among("input_links", "owner", chunk),
        ]);
        let links = store.query_projected("input_links", &columns, Some(&which), &[], None, None);
        for link in links.map_err(Db::kit)? {
            let (_, Some(owner), key, digest, damage) = link_identity(&link)? else { continue };
            let Some(keys) = missing.get_mut(owner.as_str()) else { continue };
            if let Some(key) = key {
                if !keys.remove(key.as_str()) { continue }
                selected.push(((owner, key), digest));
            }
            unread.extend(damage);
        }
    }
    missing.retain(|_, keys| !keys.is_empty());
    exclude_direct_rows(store, &mut missing)?;
    for (test, keys) in missing {
        selected.extend(keys.into_iter().map(|key| ((test.to_owned(), key.to_owned()), None)));
    }
    Ok((selected, unread))
}

fn exclude_direct_rows(store: &dyn RowStore, missing: &mut BTreeMap<&str, HashSet<&str>>) -> Result<(), DbError> {
    let tests: Vec<_> = missing.keys().copied().collect();
    for chunk in tests.chunks(CHUNK) {
        let which = among("registration_rows", "test", chunk);
        let rows = store.query_projected("registration_rows", &["test", "key"], Some(&which), &[], None, None);
        for row in rows.map_err(Db::kit)? {
            let (Some(Text(test)), Some(Text(key))) = (row.get("test"), row.get("key")) else { continue };
            if let Some(keys) = missing.get_mut(test.as_str()) { keys.remove(key.as_str()); }
        }
    }
    Ok(())
}
