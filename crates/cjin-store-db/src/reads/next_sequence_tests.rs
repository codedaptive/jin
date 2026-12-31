// codechi:test zut
use super::next_sequence;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, OrderDirection, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow,
    TypedValue::{self, Blob, Int, Text},
};
use cjin_store::{Unread, UnreadKind};

struct Descending(Vec<TypedValue>);

impl RowStore for Descending {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "receipts");
        assert!(matches!(order, [OrderClause { direction: OrderDirection::Descending, .. }]), "{order:?}");
        assert_eq!(limit, Some(if offset == Some(0) { 1 } else { 400 }));
        let rows = self.0.iter().enumerate().map(|(at, sequence)| {
            let mut row = values(&[("id", &format!("r{at}")), ("node", "zone:a"), ("level", "zut"), ("code", &format!("c{at}"))], &[]);
            row.insert("sequence".into(), sequence.clone());
            StorageRow::new(row)
        });
        Ok(rows.skip(offset.unwrap_or(0)).take(limit.unwrap_or(usize::MAX)).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn next_is_one_above_the_highest_readable_sequence() {
    let text = || Text("x".into());
    let blob = || Blob(vec![1, 2]);
    let mut past_first_page = vec![blob(); 401];
    past_first_page.push(Int(7));
    let mut failures = Vec::new();
    for (case, sequences, expected, named) in [
        ("readable", vec![Int(4), Int(2)], 5, 0),
        ("unreadable first", vec![text(), blob(), Int(4)], 5, 2),
        ("all unreadable", vec![text(), blob()], 1, 2),
        ("empty", vec![], 1, 0),
        ("past the first page", past_first_page, 8, 401),
    ] {
        let mut unread = Vec::new();
        let next = next_sequence(&Descending(sequences), "receipts", None, &mut unread).unwrap();
        if next != expected {
            failures.push(format!("{case}: next {next}, expected {expected}"));
        }
        let expected_unread: Vec<_> = (0..named).map(|at| (
            vec![Some(Text("receipts".into())), Some(Text(format!("r{at}")))],
            Unread { kind: UnreadKind::Receipt, name: format!("zone:a zut c{at}"), reason: "its sequence cannot be read".into() },
        )).collect();
        let actual_unread: Vec<_> = unread.into_iter().map(|item| (item.key, item.unread)).collect();
        if actual_unread != expected_unread {
            failures.push(format!("{case}: {} named {:?}, expected {named}", actual_unread.len(), actual_unread.first()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
