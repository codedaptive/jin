use super::doomed_receipts::doomed_receipts;
use crate::support::among::among;
use crate::support::chunk::CHUNK;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::DbError;

pub(crate) fn standing(
    store: &dyn RowStore, table: &str, receipt: &str, which: StoragePredicate, unread: &mut Vec<Unmet>,
) -> Result<StoragePredicate, DbError> {
    let (doomed, damaged) = doomed_receipts(store)?;
    unread.extend(damaged);
    let ids: Vec<_> = doomed.iter().map(String::as_str).collect();
    let mut terms = vec![which];
    terms.extend(ids.chunks(CHUNK).map(|chunk| StoragePredicate::Not(Box::new(among(table, receipt, chunk)))));
    Ok(StoragePredicate::And(terms))
}

#[cfg(test)]
#[path = "standing_tests.rs"]
mod tests;
