// codechi:test zut
use super::*;
use cjin_store::Unusable;
use std::time::Duration;

struct Rows;

impl RowStore for Rows {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(vec![StorageRow::new(Values::from([("source".into(), TypedValue::Text(table.into()))]))])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        unreachable!()
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }
}

#[test]
fn query() {
    for limit in [Duration::ZERO, Duration::from_secs(3600)] {
        let deadline = Deadline::new(limit);
        let missed = std::sync::OnceLock::new();
        let rows = Budgeted {
            store: &Rows, deadline: &deadline, call: "rows_of", since: Instant::now(), missed: &missed,
        };
        let result = rows.query("paths", None, &[], None, None).map_err(ccsrv_db::Db::kit);
        if limit.is_zero() {
            assert_eq!(missed.get().unwrap().reason, "rows_of: the store's reads passed their 0 s budget");
            assert!(result.unwrap_err().to_string().contains(Unusable::TAG));
        } else {
            assert!(missed.get().is_none());
            let result = result.unwrap();
            assert_eq!(result.len(), 1);
            assert_eq!(ccsrv_db::text_of(&result[0], "source"), "paths");
        }
    }
}
