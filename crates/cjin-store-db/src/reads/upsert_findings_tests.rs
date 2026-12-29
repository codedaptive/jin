// codechi:test zut
use super::RowStore;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowKey, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use cjin_store::Finding;
use std::sync::Mutex;

const SLOW_AB: &str = "53537c3f2325c46db829f985";

struct Upserted {
    table: String,
    keys: Vec<String>,
    id: String,
    kind: String,
    test: String,
    files: String,
    message: String,
    time: i64,
}

struct Rows(Mutex<Vec<Upserted>>);

fn text(values: &Values, column: &str) -> String {
    let Some(TypedValue::Text(value)) = values.get(column) else { panic!("{column} is not text") };
    value.clone()
}

impl RowStore for Rows {
    fn upsert(&self, table: &str, values: Values, keys: &[String]) -> StorageResult<RowHandle> {
        let Some(TypedValue::Int(time)) = values.get("time") else { panic!("time is not an integer") };
        self.0.lock().unwrap().push(Upserted {
            time: *time,
            table: table.into(),
            keys: keys.to_vec(),
            id: text(&values, "id"),
            kind: text(&values, "kind"),
            test: text(&values, "test"),
            files: text(&values, "files"),
            message: text(&values, "message"),
        });
        Ok(RowHandle::new(table, RowKey::nil()))
    }

    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert!(which.is_none() && table == "findings", "expected every finding's time");
        Ok(self.0.lock().unwrap().iter().map(|row| StorageRow::new(values(&[], &[("time", row.time)]))).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        unreachable!()
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> {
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
fn upsert_findings() {
    let ab = ["a".to_string(), "b".to_string()];
    let slow = || Finding::Feedback { kind: "slow", tests: &ab, message: "m".into() };
    let event = |message: &str| Finding::Event {
        kind: "error",
        test: "t",
        files: vec!["x".into(), "y".into()],
        message: message.into(),
    };
    let feedback_row = (Some(SLOW_AB), "slow", "", "a\nb", "m");
    let cases = [
        ("feedback", vec![slow()], vec![feedback_row]),
        ("same feedback twice", vec![slow(), slow()], vec![feedback_row; 2]),
        (
            "events beside feedback",
            vec![event("e1"), slow(), event("e2")],
            vec![(None, "error", "t", "x\ny", "e1"), feedback_row, (None, "error", "t", "x\ny", "e2")],
        ),
    ];
    for (name, findings, expected) in cases {
        let rows = Rows(Mutex::new(Vec::new()));
        assert!(super::upsert_findings(&rows, &findings, &mut vec![]).is_ok(), "{name}");
        let got = rows.0.into_inner().unwrap();
        assert_eq!(got.len(), expected.len(), "{name}");
        for (i, (row, (id, kind, test, files, message))) in got.iter().zip(&expected).enumerate() {
            assert_eq!(row.table, "findings", "{name} #{i}");
            assert_eq!(row.keys, ["id"], "{name} #{i}");
            assert_eq!(
                (row.kind.as_str(), row.test.as_str(), row.files.as_str(), row.message.as_str()),
                (*kind, *test, *files, *message),
                "{name} #{i}"
            );
            match id {
                Some(id) => {
                    assert_eq!(row.id, *id, "{name} #{i}");
                    if let Some(prior) = got[..i].iter().rfind(|other| other.id == row.id) {
                        assert!(row.time > prior.time, "{name} #{i}");
                    }
                }
                None => {
                    assert_ne!(row.id, SLOW_AB, "{name} #{i}");
                    assert_eq!(got.iter().filter(|other| other.id == row.id).count(), 1, "{name} #{i}");
                }
            }
        }
    }
}
