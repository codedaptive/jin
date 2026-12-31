use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::calls::unread_receipt::unread_receipt;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

pub(super) fn next_scope(
    store: &dyn RowStore, after: Option<(&String, &String)>, unread: &mut Vec<Unmet>,
) -> Result<Option<(String, String)>, DbError> {
    let table = "receipt_states";
    let node = Column::new(table, "node");
    let level = Column::new(table, "level");
    let order = [OrderClause::ascending(node.clone()), OrderClause::ascending(level.clone())];
    let mut seek = |which: Option<&StoragePredicate>| {
        let mut skipped = 0;
        loop {
            let rows = store.query_projected(table, &["id", "node", "level"], which, &order, Some(1), Some(skipped)).map_err(Db::kit)?;
            let Some(row) = rows.first() else { return Ok(None) };
            match (row.text_in("node", "node"), row.text_in("level", "level")) {
                (Ok(name), Ok(level)) => return Ok(Some((name.to_owned(), level.to_owned()))),
                (name, level) => {
                    let reason = [name.err(), level.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
                    unread.push(unread_receipt(row, "id", &reason));
                    skipped += 1;
                }
            }
        }
    };
    let Some((name, last)) = after else { return seek(None) };
    let same = StoragePredicate::And(vec![
        eq(table, "node", name), StoragePredicate::Gt(level, TypedValue::Text(last.clone())),
    ]);
    if let Some(pair) = seek(Some(&same))? {
        return Ok(Some(pair));
    }
    seek(Some(&StoragePredicate::Gt(node, TypedValue::Text(name.clone()))))
}
