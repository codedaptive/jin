use super::Walk;
use crate::pruning::prune_listings::prune_listings;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};

impl Walk {
    pub(super) fn advance_listing(&mut self, store: &dyn RowStore, after: Option<&str>) -> Result<Option<Vec<String>>, DbError> {
        let source = Column::new("inventory", "source");
        let which = after.map(|last| StoragePredicate::Gt(source.clone(), TypedValue::Text(last.into())));
        let order = [OrderClause::ascending(source)];
        let rows = store.query_projected("inventory", &["source"], which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
        let Some(row) = rows.first() else { return Ok(Some(vec!["orphans".into()])) };
        let root = text_of(row, "source");
        prune_listings(store, &root, &self.holders, &mut self.unread)?;
        Ok(Some(vec!["listings".into(), root]))
    }
}
