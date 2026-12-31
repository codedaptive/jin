// codechi:test zut
use super::{consider, registration_rows, selected_links};
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow};
use ccsrv_db::persistence_kit::TypedValue::{self, Int, Null, Text};
use cjin_store::RecordTime::At;
use std::collections::HashMap;

struct Rows(Vec<(&'static str, Values)>);

impl RowStore for Rows {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        use StoragePredicate::{And, Eq, In};
        let (column, tests) = match (table, which) {
            ("input_links", Some(And(parts))) => {
                let [Eq(scope, value), In(owner, tests)] = parts.as_slice() else { panic!() };
                assert_eq!(scope.name, "scope");
                assert_eq!(value, &text("test"));
                assert_eq!(owner.name, "owner");
                ("owner", tests)
            }
            ("registrations" | "registration_rows", Some(In(column, tests))) => {
                assert_eq!(column.name, "test");
                ("test", tests)
            }
            _ => panic!("unexpected lookup on {table}"),
        };
        Ok(self.0.iter().filter(|(name, row)| {
            *name == table && tests.contains(&row[column]) && (table != "input_links" || row["scope"] == text("test"))
        }).map(|(_, row)| StorageRow::new(row.clone())).collect())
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
        let (links, unmet) = selected_links(&Rows(vec![("input_links", link)]), &best).unwrap();
        let names: Vec<_> = unmet.iter().map(|item| {
            (item.key.clone(), item.unread.name.as_str(), item.unread.reason.as_str())
        }).collect();
        assert_eq!(names, expected, "{case}");
        assert_eq!(links, [(("t".to_owned(), "k".to_owned()), selected.map(str::to_owned))], "{case}");
    }
}

#[test]
fn keyless_link_marks_every_tied_key_for_its_owner_but_is_named_once() {
    let at = Some(At(8));
    let best = HashMap::from([("t".into(), (at, vec!["b".into(), "a".into()])), ("u".into(), (at, vec!["a".into()]))]);
    let mut link = values(&[("scope", "test"), ("owner", "t"), ("digest", "d")], &[]);
    link.insert("key".into(), TypedValue::Blob(vec![0xff]));
    let rows = Rows(vec![
        ("input_links", link),
        ("registration_rows", values(&[("test", "u"), ("key", "a")], &[])),
    ]);
    let (mut links, unread) = selected_links(&rows, &best).unwrap();
    links.sort();
    assert_eq!(links, [(("t".into(), "a".into()), None), (("t".into(), "b".into()), None)]);
    assert_eq!(unread.len(), 1);
}

#[test]
fn only_matching_inputs_can_answer_a_timed_key() {
    let rows = Rows(vec![
        ("input_links", values(&[("scope", "group"), ("owner", "t"), ("key", "k"), ("digest", "d")], &[])),
        ("input_links", values(&[("scope", "test"), ("owner", "t"), ("key", "other")], &[])),
        ("registration_rows", values(&[("test", "t"), ("key", "other")], &[])),
    ]);
    let best = HashMap::from([("t".into(), (Some(At(8)), vec!["k".into()]))]);
    let (links, unread) = selected_links(&rows, &best).unwrap();
    assert_eq!(links, [(("t".into(), "k".into()), None)]);
    assert!(unread.is_empty());
}

#[test]
fn registrations_keep_keyless_rows_only_for_requested_tests() {
    let rows = Rows(vec![
        ("registrations", values(&[("test", "t")], &[("key", 1)])),
        ("registrations", values(&[("test", "u")], &[("key", 1)])),
        ("registrations", values(&[("test", "t"), ("key", "")], &[])),
    ]);
    let grouped = registration_rows(&rows, &["t"]).unwrap();
    assert_eq!(grouped.len(), 1);
    let keys: Vec<_> = grouped["t"].iter().map(|row| row.get("key").cloned()).collect();
    assert_eq!(keys, [Some(Int(1)), Some(text(""))]);
}
