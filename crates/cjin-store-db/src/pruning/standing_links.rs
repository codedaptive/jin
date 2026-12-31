use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::reads::standing::standing;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate};
use ccsrv_db::{Db, DbError};

pub(in crate::pruning) fn standing_links(
    store: &dyn RowStore, table: &str, column: &str, value: &str, unread: &mut Vec<Unmet>,
) -> Result<Vec<String>, DbError> {
    let which = standing(store, table, "receipt", eq(table, column, value), unread)?;
    let mut parents = Vec::new();
    for link in store.query(table, Some(&which), &[], None, None).map_err(Db::kit)? {
        match link.text_in("receipt", "id") {
            Ok(id) => parents.push(id.to_owned()),
            Err(reason) => {
                unread.push(unread_receipt(&link, "receipt", &reason));
                if let Some(raw) = link.get("receipt") {
                    let owner = StoragePredicate::Eq(Column::new(table, "receipt"), raw.clone());
                    store.delete(table, &StoragePredicate::And(vec![eq(table, column, value), owner])).map_err(Db::kit)?;
                }
            }
        }
    }
    Ok(parents)
}
