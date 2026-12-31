use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::support::among_ints::among_ints;
use crate::support::chunk::CHUNK;
use crate::support::input_row::input_row;
use crate::support::missing_positions::missing_positions;
use crate::support::owner_words::owner_words;
use crate::support::predicates::{all_eq, Values};
use crate::support::set_members::set_members;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, TypedValue::Text};
use ccsrv_db::{Db, DbError};

pub(super) fn named_by_membership(store: &dyn RowStore, links: &[Values]) -> Result<Vec<Unmet>, DbError> {
    let mut unread = Vec::new();
    let order = ["key", "digest"].map(|column| OrderClause::ascending(Column::new("input_links", column)));
    for link in links {
        let (Text(scope), Text(owner)) = (&link["scope"], &link["owner"]) else { continue };
        let which = all_eq("input_links", &[("scope", scope), ("owner", owner)]);
        for old in store.query("input_links", Some(&which), &order, None, None).map_err(Db::kit)? {
            match old.text_in("digest", "digest") {
                Ok(digest) => name_set_inputs(store, digest, scope, owner, &mut unread)?,
                Err(reason) => {
                    let identity = ["scope", "owner", "key"].map(|column| old.get(column).cloned()).into();
                    unread.push(unread_input("input_links", identity, &owner_words(scope, owner), &reason));
                }
            }
        }
    }
    Ok(unread)
}

fn name_set_inputs(
    store: &dyn RowStore, digest: &str, scope: &str, owner: &str, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let test = owner_words(scope, owner);
    if let Some(members) = set_members(store, digest)? {
        name_listed_rows(store, &members, &test, unread)?;
        if missing_positions(store, members.into_iter().collect())?.is_empty() {
            return Ok(());
        }
    }
    unread.push(unread_input("input_sets", vec![Some(Text(digest.into()))], &test, "its members cannot be read"));
    Ok(())
}

fn name_listed_rows(
    store: &dyn RowStore, members: &[usize], test: &str, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let ids: Vec<i64> = members.iter().filter_map(|&id| i64::try_from(id).ok()).collect();
    let order = [OrderClause::ascending(Column::new("input_rows", "position"))];
    for chunk in ids.chunks(CHUNK) {
        let which = among_ints("input_rows", "position", chunk);
        for row in store.query("input_rows", Some(&which), &order, None, None).map_err(Db::kit)? {
            if let Err(reason) = input_row(&row) {
                let identity = ["position", "kind", "name", "hash"].map(|column| row.get(column).cloned()).into();
                unread.push(unread_input("input_rows", identity, test, &reason));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "named_by_membership_tests.rs"]
mod tests;
