// codechi:test zut
use super::{mark_rows, values, Forgetting, RowStore};
use crate::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_store::SavedRun;
use std::sync::Mutex;

struct Rows(Mutex<Vec<String>>);

impl RowStore for Rows {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok([("gone", "pass", 1), ("old", "pass", 0), ("failed", "fail", 0), ("kept", "fail", 0)]
            .into_iter().map(|(id, outcome, forgotten)| {
                StorageRow::new(values(&[("id", id), ("outcome", outcome)], &[("forgotten", forgotten)]))
            }).collect())
    }

    fn update(&self, _: &str, changes: Values, which: &StoragePredicate) -> StorageResult<usize> {
        assert!(matches!(changes.get("forgotten"), Some(TypedValue::Int(1))));
        let StoragePredicate::Eq(_, TypedValue::Text(id)) = which else { unreachable!() };
        self.0.lock().unwrap().push(id.clone());
        Ok(1)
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

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }
}

#[test]
fn marks_only_eligible_observations() {
    let runs = [SavedRun {
        test: "t", key: "k", outcome: "fail", rows: &[], duration_ms: 0, platform: "", output: "", caller: "", group: None,
    }];
    let kept = ["kept".into()];
    for (policy, count, ids) in [
        (Forgetting::all(), 3, vec!["old", "failed", "kept"]),
        (Forgetting::passes(), 1, vec!["old"]),
        (Forgetting::replacing(&runs, "t", "k", &kept), 2, vec!["old", "failed"]),
    ] {
        let rows = Rows(Mutex::default());
        let observations = rows.query("observations", None, &[], None, None).unwrap();
        assert_eq!(mark_rows(&rows, observations, &policy).unwrap(), count, "{policy:?}");
        assert_eq!(rows.0.into_inner().unwrap(), ids, "{policy:?}");
    }
}
