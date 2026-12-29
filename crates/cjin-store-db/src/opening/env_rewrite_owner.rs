use crate::calls::readable_call::TypedRow;
use crate::support::{among::among, among_ints::among_ints, chunk::CHUNK};
use crate::support::{owner_rank::owner_rank, owner_words::owner_words, ranked_owner::ranked_owner};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn env_rewrite_owner(store: &dyn RowStore, table: &str, row: &StorageRow) -> Result<String, DbError> {
    let owner = match table {
        "input_rows" => input_set_owner(store, row)?,
        "row_hashes" => path_owner(store, row)?,
        "input_blocks" => row.int_in("id", "id").ok().map(|id| format!("input block {id}")),
        _ => column_owner(table, row),
    };
    Ok(owner.unwrap_or_else(|| "the store's environment values".into()))
}

fn column_owner(table: &str, row: &StorageRow) -> Option<String> {
    let (column, scope) = match table {
        "groups" => ("name", "group"),
        "inventory_rows" => ("source", "inventory"),
        "registration_rows" | "paths" => ("test", "test"),
        "receipt_caller_env" => ("receipt", "receipt"),
        "crate_builds" => ("unit", "build"),
        _ => return None,
    };
    match row.get(column) {
        Some(TypedValue::Text(owner)) => Some(owner_words(scope, owner)),
        _ => None,
    }
}

fn input_set_owner(store: &dyn RowStore, row: &StorageRow) -> Result<Option<String>, DbError> {
    let Ok(position) = row.int_in("position", "position") else { return Ok(None) };
    let which = among_ints("input_members", "position", &[position]);
    let members = store.query_projected("input_members", &["digest"], Some(&which), &[], None, None).map_err(Db::kit)?;
    let digests: Vec<_> = members.iter().filter_map(|member| member.text_in("digest", "digest").ok())
        .filter(|digest| !digest.is_empty()).collect();
    let mut links = Vec::new();
    for chunk in digests.chunks(CHUNK) {
        let which = among("input_links", "digest", chunk);
        let columns = ["scope", "owner", "key"];
        links.extend(store.query_projected("input_links", &columns, Some(&which), &[], None, None).map_err(Db::kit)?);
    }
    Ok(first_owner(links.iter().filter_map(ranked_owner)))
}

fn path_owner(store: &dyn RowStore, row: &StorageRow) -> Result<Option<String>, DbError> {
    let same = ["kind", "name", "hash"].map(|column| {
        row.get(column).map(|value| StoragePredicate::Eq(Column::new("paths", column), value.clone()))
    });
    let Some(mut which) = same.into_iter().collect::<Option<Vec<_>>>() else { return Ok(None) };
    let test = Column::new("paths", "test");
    which.push(StoragePredicate::Gt(test.clone(), TypedValue::Text(String::new())));
    which.push(StoragePredicate::Lt(test.clone(), TypedValue::Blob(Vec::new())));
    let order = [OrderClause::ascending(test)];
    let which = StoragePredicate::And(which);
    let paths = store.query_projected("paths", &["test"], Some(&which), &order, Some(1), None).map_err(Db::kit)?;
    Ok(first_owner(paths.iter().filter_map(|path| path.text_in("test", "test").ok())
        .map(|test| owner_rank("test", test))))
}

fn first_owner<'a>(owners: impl Iterator<Item = (bool, &'a str, &'a str)>) -> Option<String> {
    owners.min().map(|(_, owner, scope)| owner_words(scope, owner))
}

#[cfg(test)]
#[path = "env_rewrite_owner_tests.rs"]
mod tests;
