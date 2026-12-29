use super::Walk;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, LEFT_AS_IT_IS};
use crate::pruning::prune::prune;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

const CODES_PER_STEP: usize = 25;

impl Walk {
    pub(super) fn advance_test(&mut self, store: &dyn RowStore, after: Option<&String>, again: bool) -> Result<Option<Vec<String>>, DbError> {
        let test = Column::new("registrations", "test");
        let which = after.map(|last| {
            let compare = if again { StoragePredicate::Gte } else { StoragePredicate::Gt };
            compare(test.clone(), TypedValue::Text(last.clone()))
        });
        let order = [OrderClause::ascending(test)];
        let mut skipped = 0;
        let name = loop {
            let rows = store.query_projected("registrations", &["test", "key"], which.as_ref(), &order, Some(1), Some(skipped))
                .map_err(Db::kit)?;
            let Some(row) = rows.first() else { return self.advance_listing(store, None) };
            let mut reason = match row.text_in("test", "test") {
                Ok(name) => break name.to_owned(),
                Err(reason) => reason,
            };
            if let Err(code) = row.text_in("key", "code") {
                reason = format!("{reason}; {code}");
            }
            let identity = ["test", "key"].map(|column| row.get(column).cloned());
            self.unread.push(unread_stored("registrations", identity.into(), "the store's test registrations", LEFT_AS_IT_IS, &reason));
            skipped += 1;
        };
        let deferred = prune(
            store, &name, cjin_store::RemovalJudge { kinds: &self.kinds, current: &self.current },
            &self.holders, CODES_PER_STEP, &mut self.tally, &mut self.unread,
        )?;
        let phase = if deferred { "tests-again" } else { "tests" };
        Ok(Some(vec![phase.into(), name]))
    }
}
