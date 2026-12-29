use super::{live, Row, RowStore, StoragePredicate, StorageRow, GROUP};
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StorageResult, TypedValue::{self, Blob, Int, Null, Text}};
use std::cmp::Ordering;
use std::sync::Mutex;

pub(crate) struct Inputs(pub(crate) Mutex<Vec<(&'static str, Values)>>);

impl Inputs {
    pub(crate) fn damaged_member(name: &str, position: i64) -> [(&'static str, Values); 2] {
        let mut member = values(&[], &[("position", position)]);
        member.insert("digest".into(), Blob(vec![0xff]));
        [
            ("input_rows", values(&[("kind", GROUP), ("name", name), ("hash", "h")], &[("position", position)])),
            ("input_members", member),
        ]
    }
}

fn matches(row: &Values, predicate: &StoragePredicate) -> bool {
    match predicate {
        StoragePredicate::And(parts) => parts.iter().all(|part| matches(row, part)),
        StoragePredicate::Eq(column, value) => row.get(&column.name) == Some(value),
        StoragePredicate::In(column, choices) => row.get(&column.name).is_some_and(|v| choices.contains(v)),
        StoragePredicate::Or(parts) => parts.iter().any(|part| matches(row, part)),
        StoragePredicate::IsNull(column) => row.get(&column.name).is_none_or(|v| *v == Null),
        StoragePredicate::Gt(column, bound) => order(row.get(&column.name), bound).is_some_and(Ordering::is_gt),
        StoragePredicate::Gte(column, bound) => order(row.get(&column.name), bound).is_some_and(Ordering::is_ge),
        StoragePredicate::Lte(column, bound) => order(row.get(&column.name), bound).is_some_and(Ordering::is_le),
        other => panic!("unexpected predicate: {other:?}"),
    }
}

fn order(held: Option<&TypedValue>, bound: &TypedValue) -> Option<Ordering> {
    match (held?, bound) {
        (Null, _) => None,
        (Int(held), Int(bound)) => Some(held.cmp(bound)),
        (Text(held), Text(bound)) => Some(held.cmp(bound)),
        (Blob(held), Blob(bound)) => Some(held.cmp(bound)),
        (Int(_), Text(_) | Blob(_)) | (Text(_), Blob(_)) => Some(Ordering::Less),
        (Text(_) | Blob(_), Int(_)) | (Blob(_), Text(_)) => Some(Ordering::Greater),
        other => panic!("unexpected comparison: {other:?}"),
    }
}

impl RowStore for Inputs {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(self.0.lock().unwrap().iter().filter(|(name, row)| *name == table && which.is_none_or(|p| matches(row, p)))
            .skip(offset.unwrap_or(0)).take(limit.unwrap_or(usize::MAX)).map(|(_, row)| StorageRow::new(row.clone())).collect())
    }

    fn delete(&self, table: &str, which: &StoragePredicate) -> StorageResult<usize> {
        let mut rows = self.0.lock().unwrap();
        let before = rows.len();
        rows.retain(|(name, row)| *name != table || !matches(row, which));
        Ok(before - rows.len())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn an_unreadable_member_digest_keeps_its_group() {
    let group = Row::new(GROUP, "build:cargo:a", "h");
    let mut unread = Vec::new();
    let store = Inputs(Mutex::new(Inputs::damaged_member(&group.name, 3).into()));
    assert!(live(&store, &group, &mut unread).unwrap());
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].key, vec![
        Some(Text("inputs".into())), Some(Text("input_members".into())), Some(Blob(vec![0xff])), Some(Int(3)),
    ]);
    assert_eq!(unread[0].unread.name, "the cargo build inputs of a");

    let path = values(&[("kind", GROUP), ("name", &group.name), ("hash", "h")], &[]);
    for (case, rows, kept) in [("no remaining link", vec![], false), ("path", vec![("paths", path)], true)] {
        let mut findings = Vec::new();
        assert_eq!(live(&Inputs(Mutex::new(rows)), &group, &mut findings).unwrap(), kept, "{case}");
        assert!(findings.is_empty(), "{case}");
    }
}
