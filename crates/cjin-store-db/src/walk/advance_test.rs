use super::Walk;
use crate::pruning::prune::prune;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};

const CODES_PER_STEP: usize = 25;

impl Walk {
    pub(super) fn advance_test(&mut self, store: &dyn RowStore, after: Option<&String>, again: bool) -> Result<Option<Vec<String>>, DbError> {
        let test = Column::new("registrations", "test");
        let which = after.map(|last| {
            let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
            compare(test.clone(), TypedValue::Text(last.clone()))
        });
        let order = [OrderClause::ascending(test)];
        let rows = store.query("registrations", which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
        let Some(row) = rows.first() else { return self.advance_listing(store, None) };
        let name = text_of(row, "test");
        let deferred = prune(
            store, &name, cjin_store::RemovalJudge { kinds: &self.kinds, current: &self.current },
            &self.holders, CODES_PER_STEP, &mut self.tally, &mut self.unread,
        )?;
        let phase = if deferred { "tests-again" } else { "tests" };
        Ok(Some(vec![phase.into(), name]))
    }
}
