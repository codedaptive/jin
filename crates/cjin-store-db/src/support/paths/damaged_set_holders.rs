use crate::calls::unmet::Unmet;
use crate::support::input_owners::InputOwners;
use crate::support::{among::among, chunk::CHUNK, held_keys::held_keys, link_identity::link_identity, usable_sets::usable_sets};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate::{And, Gt, Gte, Lt}, TypedValue::{Blob, Text}};
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

type Holders = BTreeSet<(String, String, String)>;

pub(super) fn damaged_set_holders(store: &dyn RowStore) -> Result<(Holders, Vec<Unmet>), DbError> {
    let digest = Column::new("input_sets", "digest");
    let order = [OrderClause::ascending(digest.clone())];
    let mut holders = Holders::new();
    let mut unread = Vec::new();
    let mut after = Gte(digest.clone(), Text(String::new()));
    loop {
        let which = And(vec![after, Lt(digest.clone(), Blob(Vec::new()))]);
        let rows = store.query_projected("input_sets", &["digest"], Some(&which), &order, Some(CHUNK), None)
            .map_err(Db::kit)?;
        let page: Vec<_> = rows.iter().map(|row| text_of(row, "digest")).collect();
        let scanned: Vec<_> = page.iter().map(String::as_str).collect();
        let usable = usable_sets(store, &scanned)?;
        let damaged: Vec<_> = scanned.into_iter().filter(|digest| !usable.contains(*digest)).collect();
        for chunk in damaged.chunks(CHUNK) {
            let which = among("input_links", "digest", chunk);
            let links = store.query_projected("input_links", InputOwners::LINK_COLUMNS, Some(&which), &[], None, None)
                .map_err(Db::kit)?;
            for link in links {
                let (scope, owner, key, _, damage) = link_identity(&link)?;
                unread.extend(damage);
                let (Some(scope @ ("test" | "group")), Some(owner)) = (scope.as_deref(), owner) else { continue };
                let keys = held_keys(store, scope, &owner, key)?;
                holders.extend(keys.into_iter().map(|key| (scope.to_string(), owner.clone(), key)));
            }
        }
        match page.last() {
            Some(last) if page.len() == CHUNK => after = Gt(digest.clone(), Text(last.clone())),
            _ => return Ok((holders, unread)),
        }
    }
}

#[cfg(test)]
#[path = "damaged_set_holders_tests.rs"]
mod tests;
