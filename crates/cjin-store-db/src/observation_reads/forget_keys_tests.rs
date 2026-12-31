// codechi:test zut
use super::{mark_rows, values, Forgetting, RowStore};
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_store::SavedRun;
use std::sync::Mutex;

struct Rows(Mutex<Vec<i64>>);

impl RowStore for Rows {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "outputs" {
            let mut outputs: Vec<_> = (0..=6).map(|serial| StorageRow::new(values(&[("text", "log")], &[("serial", serial)]))).collect();
            outputs.push(StorageRow::new(values(&[], &[("serial", 7), ("text", 3)])));
            return Ok(outputs);
        }
        assert_eq!(table, "observations");
        Ok([
            ("gone", "pass", &[("forgotten", 1)][..]),
            ("old", "pass", &[("forgotten", 0)]),
            ("failed", "fail", &[("forgotten", 0)]),
            ("kept", "fail", &[("forgotten", 0)]),
            ("blob reason", "pass", &[("forgotten", 0), ("reason", 3)]),
            ("no outcome text", "pass", &[("forgotten", 0), ("outcome", 3)]),
            ("output not text", "pass", &[("forgotten", 0)]),
            ("no output", "pass", &[("forgotten", 0)]),
        ].into_iter().zip(1..).map(|((id, outcome, ints), serial)| {
            let ints = [&[("time", 1), ("versions", 0), ("serial", serial)][..], ints].concat();
            StorageRow::new(values(&[("id", id), ("outcome", outcome)], &ints))
        }).collect())
    }

    fn update(&self, _: &str, changes: Values, which: &StoragePredicate) -> StorageResult<usize> {
        assert!(matches!(changes.get("forgotten"), Some(TypedValue::Int(1))));
        let StoragePredicate::In(column, among) = which else { unreachable!() };
        let [TypedValue::Int(serial)] = among[..] else { unreachable!() };
        assert_eq!(column.name, "serial");
        self.0.lock().unwrap().push(serial);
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
        test: "t", key: "k", outcome: "fail", rows: &[], duration_ms: Some(0), platform: "", output: "", caller: "", group: None, reason: None,
    }];
    let kept = ["kept".into()];
    for (policy, count, serials) in [
        (Forgetting::all(), 3, vec![2, 3, 4]),
        (Forgetting::every(), 7, vec![2, 3, 4, 5, 6, 7, 8]),
        (Forgetting::replacing(&cjin_store::RunnerKinds::new(), &runs, "t", "k", &kept), 6, vec![2, 3, 5, 6, 7, 8]),
    ] {
        let rows = Rows(Mutex::default());
        let mut observations = rows.query("observations", None, &[], None, None).unwrap();
        observations.push(StorageRow::new(values(
            &[("id", "text serial"), ("outcome", "pass"), ("serial", "x")], &[("time", 1), ("versions", 0), ("forgotten", 0)],
        )));
        assert_eq!(mark_rows(&rows, &observations, &policy).unwrap(), count, "{policy:?}");
        assert_eq!(rows.0.into_inner().unwrap(), serials, "{policy:?}");
    }
}
