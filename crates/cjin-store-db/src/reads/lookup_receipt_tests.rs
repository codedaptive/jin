// codechi:test zut
use super::lookup_receipt;
use crate::calls::unmet::Unmet;
use crate::support::chunk::CHUNK;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, OrderDirection, RowHandle, RowStore, StorageError, StoragePredicate};
use ccsrv_db::persistence_kit::{StorageResult, StorageRow, TypedValue};
use ccsrv_db::persistence_kit::TypedValue::{Blob, Int, Null, Text};
use std::cmp::Ordering;

fn order(left: &TypedValue, right: &TypedValue) -> Ordering {
    let rank = |value: &TypedValue| match value { Null => 0, Int(_) => 1, Text(_) => 2, _ => 3 };
    match (left, right) {
        (Int(a), Int(b)) => a.cmp(b),
        (Text(a), Text(b)) => a.cmp(b),
        (Blob(a), Blob(b)) => a.cmp(b),
        _ => rank(left).cmp(&rank(right)),
    }
}

fn matches(row: &StorageRow, which: &StoragePredicate) -> bool {
    use StoragePredicate::{And, Eq, Gte, In, IsNull, IsTrue, Lt, Not, Or};
    let at = |name: &str| row.values.get(name).unwrap_or(&Null);
    let against = |name: &str, value: &TypedValue| (at(name) != &Null).then(|| order(at(name), value));
    match which {
        IsTrue => true,
        And(terms) => terms.iter().all(|term| matches(row, term)),
        Or(terms) => terms.iter().any(|term| matches(row, term)),
        Not(term) => !matches(row, term),
        IsNull(column) => at(&column.name) == &Null,
        Eq(column, value) => against(&column.name, value) == Some(Ordering::Equal),
        Lt(column, value) => against(&column.name, value) == Some(Ordering::Less),
        Gte(column, value) => against(&column.name, value).is_some_and(Ordering::is_ge),
        In(column, values) => values.contains(at(&column.name)),
        other => panic!("unexpected predicate {other:?}"),
    }
}

struct Receipts(Option<Vec<StorageRow>>);

impl RowStore for Receipts {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, by: &[OrderClause], limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "holds" {
            return Ok(Vec::new());
        }
        let Some(stored) = &self.0 else {
            return Err(StorageError::BackendError { underlying: "query refused".into() });
        };
        let mut rows: Vec<_> = stored.iter().filter(|row| which.is_none_or(|w| matches(row, w))).cloned().collect();
        rows.sort_by(|a, b| by.iter().fold(Ordering::Equal, |found, clause| {
            let name = &clause.column.name;
            let next = order(a.values.get(name).unwrap_or(&Null), b.values.get(name).unwrap_or(&Null));
            found.then(match clause.direction {
                OrderDirection::Ascending => next,
                OrderDirection::Descending => next.reverse(),
            })
        }));
        Ok(rows.into_iter().skip(offset.unwrap_or(0)).take(limit.unwrap_or(usize::MAX)).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

fn row(id: &str, node: TypedValue, level: TypedValue, code: TypedValue, sequence: TypedValue) -> StorageRow {
    StorageRow::from_pairs([
        ("id", Text(id.into())), ("node", node), ("level", level), ("code", code), ("sequence", sequence),
    ])
}

fn text(value: &str) -> TypedValue {
    Text(value.into())
}

fn exact(id: &str, sequence: TypedValue) -> StorageRow {
    row(id, text("n"), text("l"), text("c"), sequence)
}

fn look(rows: Vec<StorageRow>) -> (Option<TypedValue>, Vec<Unmet>) {
    let mut unread = Vec::new();
    let scope = [("node", "n"), ("level", "l"), ("code", "c")];
    let found = lookup_receipt(&Receipts(Some(rows)), "receipts", &scope, &mut unread).unwrap();
    (found.map(|row| row.values["id"].clone()), unread)
}

#[test]
fn damage_under_each_prefix_blocks_unless_older_and_is_always_named() {
    let damaged = |sequence: i64| [
        row("node", Null, text("l"), text("c"), Int(sequence)),
        row("level", text("n"), Int(1), text("c"), Int(sequence)),
        row("code", text("n"), text("l"), Blob(vec![1]), Int(sequence)),
    ];
    for at in 0..3 {
        for (sequence, answer) in [(4, Some(text("found"))), (5, None), (6, None)] {
            let (found, unread) = look(vec![exact("found", Int(5)), damaged(sequence)[at].clone()]);
            assert_eq!((found, unread.len()), (answer, 1), "field {at}, sequence {sequence}");
        }
    }
}

#[test]
fn unreadable_sequences_block_on_damaged_and_exact_rows() {
    for rows in [
        vec![exact("found", Int(5)), row("x", Null, text("l"), text("c"), Null)],
        vec![exact("found", Int(5)), exact("x", text("later"))],
        vec![exact("found", Int(5)), exact("x", Null)],
        vec![exact("x", Null)],
    ] {
        let (found, unread) = look(rows);
        assert_eq!((found, unread.len()), (None, 1));
    }
}

#[test]
fn damage_outside_the_prefix_neither_blocks_nor_is_named() {
    let (found, unread) = look(vec![
        exact("found", Int(5)),
        row("level", text("other"), Null, text("c"), Int(9)),
        row("code", text("n"), text("other"), Null, Int(9)),
    ]);
    assert_eq!((found, unread.len()), (Some(text("found")), 0));
}

#[test]
fn one_notice_carries_every_key_and_sequence_reason() {
    let (found, unread) = look(vec![row("x", Null, Int(1), Blob(vec![1]), Null)]);
    assert_eq!((found, unread.len()), (None, 1));
    let reason = &unread[0].unread.reason;
    assert_eq!(reason.split("; ").count(), 4, "{reason}");
    for field in ["node", "level", "code", "sequence"] {
        assert!(reason.contains(field), "{reason}");
    }
}

#[test]
fn damaged_rows_past_one_chunk_are_each_named_once() {
    let rows = (0..CHUNK + 1).map(|n| row(&format!("{n:04}"), Null, text("l"), text("c"), Int(1)));
    let (found, unread) = look(rows.collect());
    assert_eq!((found, unread.len()), (None, CHUNK + 1));
    let keys: std::collections::BTreeSet<_> = unread.iter().map(|unmet| format!("{:?}", unmet.key)).collect();
    assert_eq!(keys.len(), CHUNK + 1);
}

#[test]
fn a_query_error_is_returned() {
    let error = lookup_receipt(&Receipts(None), "receipts", &[("node", "n")], &mut Vec::new()).unwrap_err();
    assert!(error.to_string().contains("query refused"), "{error}");
}
