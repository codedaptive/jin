use super::doomed_receipts::doomed_receipts;
use super::inputs::{among, CHUNK};
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::DbError;

pub(super) fn standing(
    store: &dyn RowStore, table: &str, receipt: &str, which: StoragePredicate,
) -> Result<StoragePredicate, DbError> {
    let doomed = doomed_receipts(store)?;
    let ids: Vec<_> = doomed.iter().map(String::as_str).collect();
    let mut terms = vec![which];
    terms.extend(ids.chunks(CHUNK).map(|chunk| StoragePredicate::Not(Box::new(among(table, receipt, chunk)))));
    Ok(StoragePredicate::And(terms))
}
