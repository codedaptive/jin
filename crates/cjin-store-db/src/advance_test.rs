use super::prune_step::Walk;
use super::prune::prune;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};
use super::CODES_PER_STEP;

impl Walk {
    pub(super) fn advance_test(&mut self, store: &dyn RowStore, after: Option<&String>, again: bool) -> Result<Option<Vec<String>>, DbError> {
        let test = Column::new("registrations", "test");
        let which = after.map(|last| {
            let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
            compare(test.clone(), TypedValue::Text(last.clone()))
        });
        let order = [OrderClause::ascending(test)];
        let rows = store.query("registrations", which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
        let Some(row) = rows.first() else { return Ok(Some(vec!["listings".into()])) };
        let name = text_of(row, "test");
        let deferred = prune(store, &name, &self.current, &self.folders, &self.commits, CODES_PER_STEP, &mut self.tally)?;
        let phase = if deferred { "tests-again" } else { "tests" };
        Ok(Some(vec![phase.into(), name]))
    }
}
