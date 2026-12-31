// codechi:test zut
use super::RowStore;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowKey, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use cjin_store::Finding;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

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

struct Rows(Mutex<Vec<Upserted>>, Vec<Values>, AtomicUsize);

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
        assert_eq!(table, "findings");
        self.2.fetch_add(1, Ordering::Relaxed);
        let mut rows = self.1.clone();
        rows.extend(self.0.lock().unwrap().iter().map(|row| values(
            &[("id", &row.id), ("kind", &row.kind), ("test", &row.test), ("files", &row.files), ("message", &row.message)],
            &[("time", row.time)],
        )));
        if which.is_some() { rows.truncate(1); }
        Ok(rows.into_iter().map(StorageRow::new).collect())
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
fn upsert_findings_keeps_a_damaged_feedback_and_writes_its_peer_in_one_read() {
    let mut damaged = values(
        &[("id", SLOW_AB), ("kind", "slow"), ("test", ""), ("files", "a\nb"), ("message", "original")],
        &[("time", 8_000_000_000_000_000_000)],
    );
    damaged.insert("message".into(), TypedValue::Blob(vec![0xff]));
    let rows = Rows(Mutex::new(vec![]), vec![damaged.clone()], AtomicUsize::new(0));
    let bad = ["a".to_string(), "b".to_string()];
    let good = ["c".to_string()];
    let findings = [
        Finding::Feedback { kind: "slow", tests: &bad, message: "new".into() },
        Finding::Feedback { kind: "slow", tests: &good, message: "new".into() },
        Finding::Feedback { kind: "slow", tests: &good, message: "new".into() },
    ];
    let mut unread = vec![];
    super::upsert_findings(&rows, &findings, &mut unread).unwrap();
    let written = rows.0.lock().unwrap();
    assert_eq!(written.len(), 2);
    assert!(written.iter().all(|row| row.files == "c" && row.message == "new" && row.id != SLOW_AB));
    assert_eq!(written[0].time, 8_000_000_000_000_000_001);
    assert_eq!(written[1].time, 8_000_000_000_000_000_002);
    assert_eq!(rows.1, vec![damaged]);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.name, "a");
    assert!(unread[0].unread.reason.contains("message"));
    assert_eq!(rows.2.load(Ordering::Relaxed), 1);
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
        let rows = Rows(Mutex::new(Vec::new()), vec![], AtomicUsize::new(0));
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
