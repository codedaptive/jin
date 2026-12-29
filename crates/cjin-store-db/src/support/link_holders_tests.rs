// codechi:test zut
use super::link_holders;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::program_hash;
use std::collections::BTreeSet;

struct Inputs(Vec<(&'static str, Values)>);

fn matches(row: &Values, which: &StoragePredicate) -> bool {
    match which {
        StoragePredicate::And(all) => all.iter().all(|one| matches(row, one)),
        StoragePredicate::Eq(column, value) => row.get(&column.name) == Some(value),
        StoragePredicate::In(column, among) => row.get(&column.name).is_some_and(|value| among.contains(value)),
        _ => unreachable!(),
    }
}

impl RowStore for Inputs {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(self.0.iter().filter(|(name, row)| *name == table && which.is_none_or(|p| matches(row, p)))
            .map(|(_, row)| StorageRow::new(row.clone())).collect())
    }

    fn count(&self, table: &str, which: Option<&StoragePredicate>) -> StorageResult<usize> {
        Ok(self.query(table, which, &[], None, None)?.len())
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn link_holders_uses_only_listed_positions_and_names_damage_under_readable_owners() {
    use TypedValue::{Int, Text};
    let text = |s: &str| Some(Text(s.into()));
    let held = BTreeSet::from([("test".to_owned(), "t".to_owned(), "k".to_owned())]);
    let identity = vec![text("inputs"), text("input_rows"), Some(Int(3)), text("wt"), text("a.rs"), Some(Int(9))];
    let bad_hash = (identity.clone(), "t", "its hash cannot be read");
    let digest = program_hash(b"[3]");
    for (case, hash, wanted, owners, expected_holders, expected_unread) in [
        ("readable", Text("h".into()), None, vec!["t"], held.clone(), vec![]),
        ("listed bad hash", Int(9), None, vec!["t"], held.clone(), vec![bad_hash.clone()]),
        ("bad hash with filter", Int(9), Some("h"), vec!["t"], held.clone(), vec![bad_hash.clone()]),
        ("different hash", Text("other".into()), Some("h"), vec!["t"], BTreeSet::new(), vec![]),
        ("matching hash", Text("h".into()), Some("h"), vec!["t"], held, vec![]),
        ("shared damaged row", Int(9), None, vec!["u", "t"], BTreeSet::from([
            ("test".to_owned(), "t".to_owned(), "k".to_owned()),
            ("test".to_owned(), "u".to_owned(), "k".to_owned()),
        ]), vec![bad_hash, (identity, "u", "its hash cannot be read")]),
    ] {
        let mut input = values(&[("kind", "wt"), ("name", "a.rs")], &[("position", 3)]);
        input.insert("hash".into(), hash);
        let mut rows = vec![
            ("input_rows", input),
            ("input_members", values(&[("digest", &digest)], &[("position", 3)])),
            ("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])),
        ];
        for owner in owners {
            rows.push(("input_links", values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", &digest)], &[])));
        }
        let (holders, unread) = link_holders(&Inputs(rows), "wt", "a.rs", wanted).unwrap();
        let actual_unread: Vec<_> = unread.iter().map(|item| {
            (item.key.clone(), item.unread.name.as_str(), item.unread.reason.as_str())
        }).collect();
        assert_eq!((holders, actual_unread), (expected_holders, expected_unread), "{case}");
    }
}
