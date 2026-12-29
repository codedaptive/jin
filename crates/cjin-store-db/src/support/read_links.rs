use super::links::Link;
use super::owner_words::owner_words;
use super::predicates::all_eq;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};

pub(super) fn read_links(
    store: &dyn RowStore, scope: &str, owner: &str, key: Option<&str>,
) -> Result<(Vec<Link>, Vec<Unmet>), DbError> {
    let mut pairs = vec![("scope", scope), ("owner", owner)];
    pairs.extend(key.map(|k| ("key", k)));
    let found = store.query("input_links", Some(&all_eq("input_links", &pairs)), &[], None, None).map_err(Db::kit)?;
    let mut links = Vec::with_capacity(found.len());
    let mut unread = Vec::new();
    for row in found {
        let digest = match row.text_in("digest", "digest") {
            Ok(value) => Some(value.to_owned()),
            Err(reason) => {
                let identity = ["scope", "owner", "key"].map(|c| row.get(c).cloned());
                unread.push(unread_input("input_links", identity.into(), &owner_words(scope, owner), &reason));
                None
            }
        };
        links.push((owner.to_owned(), text_of(&row, "key"), digest));
    }
    Ok((links, unread))
}

#[cfg(test)]
#[path = "read_links_tests.rs"]
mod tests;
