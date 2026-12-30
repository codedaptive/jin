use super::Walk;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, LEFT_AS_IT_IS, PRUNE_REMOVED};
use crate::pruning::prune_listings::prune_listings;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, StorageRow, TypedValue};
use ccsrv_db::{Db, DbError};

impl Walk {
    pub(super) fn advance_listing(&mut self, store: &dyn RowStore, after: Option<&str>) -> Result<Option<Vec<String>>, DbError> {
        let source = Column::new("inventory", "source");
        let which = after.map(|last| StoragePredicate::Gt(source.clone(), TypedValue::Text(last.into())));
        let order = [OrderClause::ascending(source)];
        let mut skipped = 0;
        loop {
            let rows = store.query_projected("inventory", &["source", "key"], which.as_ref(), &order, Some(1), Some(skipped)).map_err(Db::kit)?;
            let Some(row) = rows.first() else { return Ok(Some(vec!["orphans".into()])) };
            let mut reason = match row.text_in("source", "source") {
                Ok(root) => {
                    prune_listings(store, root, &self.holders, &mut self.unread)?;
                    return Ok(Some(vec!["listings".into(), root.into()]));
                }
                Err(reason) => reason,
            };
            if let Err(key) = row.text_in("key", "key") {
                reason = format!("{reason}; {key}");
            }
            let removed = remove_unreadable_source(store, row)?;
            let meaning = if removed { PRUNE_REMOVED } else { LEFT_AS_IT_IS };
            let identity = ["source", "key"].map(|column| row.get(column).cloned());
            self.unread.push(unread_stored("inventory", identity.into(), "the store's listings", meaning, &reason));
            if removed {
                let mut cursor = vec!["listings".into()];
                cursor.extend(after.map(str::to_owned));
                return Ok(Some(cursor));
            }
            skipped += 1;
        }
    }
}

fn remove_unreadable_source(store: &dyn RowStore, row: &StorageRow) -> Result<bool, DbError> {
    let (Some(source), Some(key)) = (row.get("source"), row.get("key")) else { return Ok(false) };
    let exact = |table: &str, column: &str, value: &TypedValue| match value {
        TypedValue::Null => StoragePredicate::IsNull(Column::new(table, column)),
        _ => StoragePredicate::Eq(Column::new(table, column), value.clone()),
    };
    let listing = |table: &str| StoragePredicate::And(vec![exact(table, "source", source), exact(table, "key", key)]);
    if store.delete("inventory", &listing("inventory")).map_err(Db::kit)? == 0 {
        return Ok(false);
    }
    for table in ["inventory_rows", "inventory_files"] {
        store.delete(table, &listing(table)).map_err(Db::kit)?;
    }
    let link = StoragePredicate::And(vec![
        eq("input_links", "scope", "inventory"),
        exact("input_links", "owner", source),
        exact("input_links", "key", key),
    ]);
    store.delete("input_links", &link).map_err(Db::kit)?;
    Ok(true)
}
