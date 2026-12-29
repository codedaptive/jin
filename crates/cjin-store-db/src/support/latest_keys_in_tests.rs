// codechi:test zut
use super::{consider, selected_links};
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue::{self, Int, Null, Text},
};
use cjin_store::RecordTime::At;
use std::collections::HashMap;

struct Link(Values);

impl RowStore for Link {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_links");
        Ok(vec![StorageRow::new(self.0.clone())])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

fn text(value: &str) -> TypedValue { Text(value.into()) }

#[test]
fn older_rows_cannot_break_a_tie_or_displace_a_newer_key() {
    let mut best = (None, Vec::new());
    for (time, key, expected) in [
        (0, "first", vec!["first"]),
        (0, "second", vec!["first", "second"]),
        (-1, "older", vec!["first", "second"]),
        (1, "third", vec!["third"]),
        (0, "last", vec!["third"]),
    ] {
        consider(&mut best, cjin_store::RecordTime::At(time), || key.into());
        assert_eq!(best.1, expected, "{key}");
    }
}

#[test]
fn a_link_whose_digest_cannot_be_read_is_selected_without_one_and_named() {
    let best = HashMap::from([("t".to_owned(), (Some(At(10)), vec!["k".to_owned()]))]);
    let named = |reason| vec![(
        ["inputs", "input_links", "test", "t", "k"].map(|cell| Some(text(cell))).to_vec(), "t", reason,
    )];
    for (case, digest, selected, expected) in [
        ("readable", text("d"), Some("d"), vec![]),
        ("not text", Int(5), None, named("its digest cannot be read")),
        ("null", Null, None, named("it has no digest")),
    ] {
        let mut link = values(&[("scope", "test"), ("owner", "t"), ("key", "k")], &[]);
        link.insert("digest".into(), digest);
        let (links, unmet) = selected_links(&Link(link), &best).unwrap();
        let names: Vec<_> = unmet.iter().map(|item| {
            (item.key.clone(), item.unread.name.as_str(), item.unread.reason.as_str())
        }).collect();
        assert_eq!(names, expected, "{case}");
        assert_eq!(links, [(("t".to_owned(), "k".to_owned()), selected.map(str::to_owned))], "{case}");
    }
}
