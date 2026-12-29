use super::newest_readable::newest_readable;
use super::non_text::non_text;
use super::standing::standing;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::chunk::CHUNK;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow};
use ccsrv_db::{Db, DbError};

pub(super) fn lookup_receipt(
    store: &dyn RowStore, table: &str, scope: &[(&str, &str)], unread: &mut Vec<Unmet>,
) -> Result<Option<StorageRow>, DbError> {
    let kept = standing(store, table, "id", StoragePredicate::IsTrue, unread)?;
    let prefix = |len: usize, last: Option<StoragePredicate>| {
        let terms = scope[..len].iter().map(|(field, value)| eq(table, field, value));
        StoragePredicate::And(std::iter::once(kept.clone()).chain(terms).chain(last).collect())
    };
    let exact = prefix(scope.len(), None);
    let found = newest_readable(store, table, Some(&exact), &mut Vec::new())?;
    let newest = found.as_ref().and_then(|row| row.int_in("sequence", "sequence").ok());
    let order = [OrderClause::ascending(Column::new(table, "id"))];
    let damaged = scope.iter().enumerate().map(|(at, (field, _))| prefix(at, Some(non_text(table, field))));
    let mut blocked = false;
    for which in std::iter::once(exact.clone()).chain(damaged) {
        for offset in (0..).step_by(CHUNK) {
            let rows = store.query(table, Some(&which), &order, Some(CHUNK), Some(offset)).map_err(Db::kit)?;
            for row in &rows {
                let sequence = row.int_in("sequence", "sequence");
                let older = sequence.as_ref().is_ok_and(|&older| Some(older) < newest);
                let reasons: Vec<_> = scope.iter().filter_map(|(field, _)| row.text_in(field, field).err())
                    .chain(sequence.err()).collect();
                if !reasons.is_empty() {
                    blocked |= !older;
                    unread.push(unread_receipt(row, "id", &reasons.join("; ")));
                }
            }
            if rows.len() < CHUNK {
                break;
            }
        }
    }
    Ok(found.filter(|_| !blocked))
}

#[cfg(test)]
#[path = "lookup_receipt_tests.rs"]
mod tests;
