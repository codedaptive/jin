// codechi:test zut
use super::{BTreeSet, RowStore, NOT_SHOWN};
use crate::observation_reads::feedback_id::feedback_id;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use cjin_store::UnreadKind;

struct Rows(Vec<Values>);

impl RowStore for Rows {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(self.0.iter().cloned().map(StorageRow::new).collect())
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

fn finding(kind: &str, test: &str, files: &str) -> Values {
    let id = feedback_id(kind, if test.is_empty() { files } else { test });
    values(&[("id", &id), ("kind", kind), ("test", test), ("files", files), ("message", "m")], &[("time", 1)])
}

fn damaged(mut row: Values, column: &str) -> Values {
    row.insert(column.into(), TypedValue::Blob(vec![0xff]));
    row
}

fn check(name: &str, rows: Vec<Values>, asked: &str, protected: bool, owner: &str, reason: &str) {
    let ids = BTreeSet::from([asked.to_string()]);
    let mut unread = vec![];
    let (got, _) = super::protected_findings(&Rows(rows), &ids, &mut unread).unwrap();
    assert_eq!(got, if protected { ids } else { BTreeSet::new() }, "{name}");
    assert_eq!(unread.len(), 1, "{name}");
    assert_eq!(unread[0].unread.name, owner, "{name}");
    assert!(unread[0].unread.reason.contains(reason), "{name}: {}", unread[0].unread.reason);
    assert_eq!(unread[0].unread.kind, UnreadKind::StoredRecord { meaning: NOT_SHOWN }, "{name}");
}

#[test]
fn a_damaged_pending_finding_is_protected_and_its_peer_is_not() {
    let asked = feedback_id("pending", "bad");
    for column in ["id", "kind", "test", "files", "message", "time"] {
        let owner = if column == "test" { "the store's findings" } else { "bad" };
        let rows = vec![damaged(finding("pending", "bad", "[]"), column), finding("pending", "good", "[]")];
        check(column, rows, &asked, column != "id", owner, column);
    }
}

#[test]
fn a_damaged_feedback_finding_is_protected_under_its_verified_test() {
    let asked = feedback_id("slow", "a\nb");
    for (column, owner) in [
        ("id", "the store's findings"),
        ("kind", "the store's findings"),
        ("files", "the store's findings"),
        ("test", "a"),
        ("message", "a"),
    ] {
        check(column, vec![damaged(finding("slow", "", "a\nb"), column)], &asked, column != "id", owner, column);
    }
}

#[test]
fn unreadable_id_and_test_are_both_named_without_protecting_a_peer() {
    let row = damaged(damaged(finding("pending", "bad", "[]"), "id"), "test");
    let ids = BTreeSet::from([feedback_id("pending", "bad"), feedback_id("pending", "good")]);
    let mut unread = vec![];
    let (protected, _) = super::protected_findings(&Rows(vec![row, finding("pending", "good", "[]")]), &ids, &mut unread).unwrap();
    assert!(protected.is_empty());
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.name, "the store's findings");
    assert!(unread[0].unread.reason.contains("id"));
    assert!(unread[0].unread.reason.contains("test"));
}

#[test]
fn pending_inputs_that_cannot_be_parsed_are_protected() {
    let rows = vec![finding("pending", "bad", "not inputs")];
    check("inputs", rows, &feedback_id("pending", "bad"), true, "bad", "files");
}

#[test]
fn a_damaged_finding_nobody_asked_about_is_named_only() {
    let rows = vec![damaged(finding("pending", "other", "[]"), "message")];
    check("other", rows, &feedback_id("pending", "bad"), false, "other", "message");
}

#[test]
fn readable_findings_are_neither_protected_nor_named() {
    let rows = Rows(vec![finding("pending", "case", "[]"), finding("pending", "", "a\nb")]);
    let ids = BTreeSet::from([feedback_id("pending", "case"), feedback_id("pending", "a\nb")]);
    let mut unread = vec![];
    assert!(super::protected_findings(&rows, &ids, &mut unread).unwrap().0.is_empty());
    assert!(unread.is_empty());
}

#[test]
fn the_latest_readable_time_of_any_finding_is_returned_with_no_ids_asked() {
    let at = |test: &str, time| {
        let mut row = finding("pending", test, "[]");
        row.insert("time".into(), TypedValue::Int(time));
        row
    };
    for (name, rows, latest) in [
        ("no findings", vec![], None),
        ("latest in the middle", vec![at("a", 3), at("b", 9), at("c", 5)], Some(9)),
        ("on a damaged row", vec![at("a", 3), damaged(at("b", 9), "message")], Some(9)),
        ("unreadable time passed over", vec![at("a", 3), damaged(at("b", 9), "time")], Some(3)),
        ("no readable time", vec![damaged(at("a", 3), "time")], None),
    ] {
        let got = super::protected_findings(&Rows(rows), &BTreeSet::new(), &mut vec![]).unwrap();
        assert_eq!(got, (BTreeSet::new(), latest), "{name}");
    }
}
