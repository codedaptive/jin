use crate::inputs::{among_ints, CHUNK};
use crate::linked::linked;
use crate::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, text_of, Db, DbError};
use cjin_rows::{Row, GROUP};

pub(crate) fn live(store: &dyn RowStore, group: &Row) -> Result<bool, DbError> {
    let which = all_eq("input_rows", &[("kind", GROUP), ("name", &group.name), ("hash", &group.hash)]);
    for row in store.query("input_rows", Some(&which), &[], None, None).map_err(Db::kit)? {
        let at = among_ints("input_members", "position", &[int_of(&row, "position")]);
        let mut offset = 0;
        loop {
            let chunk = store.query("input_members", Some(&at), &[], Some(CHUNK), Some(offset)).map_err(Db::kit)?;
            if chunk.is_empty() {
                break;
            }
            let digests: Vec<_> = chunk.iter().map(|member| text_of(member, "digest")).collect();
            if linked(store, &digests.iter().map(String::as_str).collect::<Vec<_>>())? {
                return Ok(true);
            }
            if chunk.len() < CHUNK {
                break;
            }
            offset += CHUNK;
        }
    }
    named(store, group)
}

fn named(store: &dyn RowStore, group: &Row) -> Result<bool, DbError> {
    let named: [(&str, &str); 3] = [("kind", GROUP), ("name", &group.name), ("hash", &group.hash)];
    if exists(store, "paths", &named)? {
        return Ok(true);
    }
    for (table, column, scope) in [("registration_rows", "test", "test"), ("inventory_rows", "source", "inventory")] {
        for row in store.query(table, Some(&all_eq(table, &named)), &[], None, None).map_err(Db::kit)? {
            let (owner, key) = (text_of(&row, column), text_of(&row, "key"));
            let listed = scope == "test" || exists(store, "inventory", &[("source", &owner), ("key", &key)])?;
            if listed && !exists(store, "input_links", &[("scope", scope), ("owner", &owner), ("key", &key)])? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn exists(store: &dyn RowStore, table: &str, pairs: &[(&str, &str)]) -> Result<bool, DbError> {
    Ok(!store.query(table, Some(&all_eq(table, pairs)), &[], Some(1), None).map_err(Db::kit)?.is_empty())
}
