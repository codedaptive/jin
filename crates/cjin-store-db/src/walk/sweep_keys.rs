use super::Walk;
use crate::calls::readable_call::TypedRow;
use crate::calls::row_match::row_match;
use crate::calls::unmet::{unread_input, unread_stored, Unmet, LEFT_AS_IT_IS, PRUNE_REMOVED};
use crate::support::chunk::CHUNK;
use crate::support::owner_words::owner_words;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};

impl Walk {
    pub(super) fn sweep_keys<const N: usize>(
        store: &dyn RowStore, table: &str, columns: [&str; N], after: &[String], unread: &mut Vec<Unmet>,
        mut remove: impl FnMut([Option<&str>; N], &mut Vec<Unmet>) -> Result<bool, DbError>,
    ) -> Result<Option<Vec<String>>, DbError> {
        let order = columns.map(|name| OrderClause::ascending(Column::new(table, name)));
        let mut remaining = CHUNK;
        for i in (0..N).rev() {
            let seek = (after.len() == N).then(|| {
                let mut terms: Vec<_> = (0..i).map(|j| eq(table, columns[j], &after[j])).collect();
                terms.push(StoragePredicate::Gt(Column::new(table, columns[i]), TypedValue::Text(after[i].clone())));
                StoragePredicate::And(terms)
            });
            let mut offset = 0;
            loop {
                let limit = remaining;
                let rows = store.query_projected(table, &columns, seek.as_ref(), &order, Some(limit), Some(offset))
                    .map_err(Db::kit)?;
                for row in &rows {
                    let fields = read_key(table, columns, row, unread);
                    if remove(fields, unread)? {
                        store.delete(table, &row_match(table, row)).map_err(Db::kit)?;
                    } else {
                        offset += 1;
                    }
                    if fields.iter().all(Option::is_some) {
                        remaining -= 1;
                        if remaining == 0 {
                            return Ok(Some(fields.into_iter().flatten().map(str::to_owned).collect()));
                        }
                    }
                }
                if rows.len() < limit { break; }
            }
            if seek.is_none() { break; }
        }
        Ok(None)
    }
}

fn read_key<'a, const N: usize>(
    table: &str, columns: [&str; N], row: &'a StorageRow, unread: &mut Vec<Unmet>,
) -> [Option<&'a str>; N] {
    let mut reasons = Vec::new();
    let fields = columns.map(|name| row.text_in(name, name).map_err(|reason| reasons.push(reason)).ok());
    if reasons.is_empty() { return fields; }
    let identity = columns.map(|column| row.get(column).cloned()).into();
    let reason = reasons.join("; ");
    unread.push(match table {
        "groups" => {
            let owner = row.text_in("name", "name").map(|name| owner_words("group", name))
                .unwrap_or_else(|_| "the store's input groups".into());
            unread_input(table, identity, &owner, &reason)
        }
        "test_programs" => {
            let owner = row.text_in("test", "test").unwrap_or("the store's test programs");
            unread_stored(table, identity, owner, LEFT_AS_IT_IS, &reason)
        }
        _ => unread_stored(table, identity, "the store's input hashes", PRUNE_REMOVED, &reason),
    });
    fields
}

#[cfg(test)]
#[path = "sweep_keys_tests.rs"]
mod tests;
