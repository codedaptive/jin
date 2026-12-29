use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};

pub(super) fn next_scope(store: &dyn RowStore, after: Option<(&String, &String)>) -> Result<Option<(String, String)>, DbError> {
    let table = "receipt_states";
    let node = Column::new(table, "node");
    let level = Column::new(table, "level");
    let order = [OrderClause::ascending(node.clone()), OrderClause::ascending(level.clone())];
    let seek = |which: Option<&StoragePredicate>| {
        let rows = store.query(table, which, &order, Some(1), None).map_err(Db::kit)?;
        Ok(rows.first().map(|row| (text_of(row, "node"), text_of(row, "level"))))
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
