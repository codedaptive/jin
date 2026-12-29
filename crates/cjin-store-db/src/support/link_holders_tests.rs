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
        StoragePredicate::IsNull(column) => matches!(row.get(&column.name), None | Some(TypedValue::Null)),
        StoragePredicate::Lt(column, TypedValue::Text(bound)) if bound.is_empty() => {
            matches!(row.get(&column.name), Some(TypedValue::Int(_)))
        }
        StoragePredicate::Gte(column, TypedValue::Blob(bound)) if bound.is_empty() => {
            matches!(row.get(&column.name), Some(TypedValue::Blob(_)))
        }
        _ => unreachable!(),
    }
}

impl RowStore for Inputs {
    fn query(
        &self, table: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let which = which.expect("reverse lookup requires a predicate");
        Ok(self.0.iter().filter(|(name, row)| *name == table && matches(row, which))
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
        ]), vec![bad_hash]),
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

#[test]
fn holders_name_only_reached_set_and_member_damage() {
    use TypedValue::{Blob, Int, Text};
    let digest = program_hash(b"[3]");
    let shared = BTreeSet::from([
        ("test".to_owned(), "a".to_owned(), "k".to_owned()),
        ("test".to_owned(), "z".to_owned(), "k".to_owned()),
    ]);
    for (table, column, identity, reason, name, expected) in [
        ("input_members", "digest", vec![Some(Blob(vec![0xff])), Some(Int(3))], "its digest cannot be read",
            "the store's input sets", BTreeSet::new()),
        ("input_sets", "members", vec![Some(Text(digest.clone()))], "its members cannot be read", "a", shared.clone()),
        ("input_sets", "digest", vec![Some(Blob(vec![0xff]))], "its digest cannot be read", "a", shared),
    ] {
        let mut rows = vec![
            ("input_rows", values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)])),
            ("input_members", values(&[("digest", &digest)], &[("position", 3)])),
            ("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])),
        ];
        for (name, row) in &mut rows {
            if *name == table { row.insert(column.into(), Blob(vec![0xff])); }
        }
        for owner in ["z", "a"] {
            rows.push(("input_links", values(&[("scope", "test"), ("owner", owner), ("key", "k"), ("digest", &digest)], &[])));
        }
        let mut unrelated = values(&[("members", "[]")], &[]);
        unrelated.insert("digest".into(), Blob(vec![0xfe]));
        rows.push(("input_sets", unrelated));
        let store = Inputs(rows);
        let (other, notices) = link_holders(&store, "wt", "other.rs", None).unwrap();
        assert!(other.is_empty() && notices.is_empty(), "{table}.{column}");
        let (holders, unread) = link_holders(&store, "wt", "a.rs", None).unwrap();
        assert_eq!(holders, expected, "{table}");
        assert_eq!(unread.len(), 1, "{table}");
        let mut key = vec![Some(Text("inputs".into())), Some(Text(table.into()))];
        key.extend(identity);
        assert_eq!(unread[0].key, key);
        assert_eq!(unread[0].unread.name, name);
        assert_eq!(unread[0].unread.reason, reason);
    }
}

#[test]
fn non_text_link_digests_make_their_holders_readers_of_every_change() {
    use TypedValue::{Blob, Int, Null, Text};
    let digest = program_hash(b"[3]");
    let mut rows = vec![
        ("input_rows", values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)])),
        ("input_members", values(&[("digest", &digest)], &[("position", 3)])),
        ("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])),
        ("input_links", values(&[("scope", "test"), ("owner", "t"), ("key", "good"), ("digest", &digest)], &[])),
    ];
    for (scope, owner, value) in [
        ("test", "t", Blob(vec![0xff])), ("test", "other", Null), ("group", "t", Int(7)),
        ("test", "empty", Text(String::new())), ("test", "missing", Text("no set".into())),
        ("test", "replacement", Text("\u{fffd}".into())),
    ] {
        let mut link = values(&[("scope", scope), ("owner", owner), ("key", "bad")], &[]);
        link.insert("digest".into(), value);
        rows.push(("input_links", link));
    }
    let store = Inputs(rows);
    let every_change = BTreeSet::from([
        ("test".into(), "t".into(), "bad".into()),
        ("test".into(), "other".into(), "bad".into()),
        ("group".into(), "t".into(), "bad".into()),
    ]);
    let mut matching = every_change.clone();
    matching.insert(("test".into(), "t".into(), "good".into()));
    for (path, hash, expected) in [
        ("other.rs", None, &every_change), ("a.rs", Some("wrong"), &every_change), ("a.rs", Some("h"), &matching),
    ] {
        let (holders, unread) = link_holders(&store, "wt", path, hash).unwrap();
        assert_eq!(&holders, expected, "{path} {hash:?}");
        assert_eq!(unread.len(), 3);
        for (scope, owner, reason) in [
            ("test", "t", "its digest cannot be read"), ("test", "other", "it has no digest"),
            ("group", "t", "its digest cannot be read"),
        ] {
            let identity = ["inputs", "input_links", scope, owner, "bad"].map(|s| Some(Text(s.into())));
            let notice = &unread.iter().find(|item| item.key == identity).unwrap().unread;
            assert_eq!(notice.name, owner);
            assert_eq!(notice.reason, reason);
        }
    }
}

fn damaged_input_with_links(links: Vec<Values>) -> Inputs {
    let digest = program_hash(b"[3]");
    let mut input = values(&[("kind", "wt"), ("name", "a.rs")], &[("position", 3)]);
    input.insert("hash".into(), TypedValue::Int(9));
    let mut rows = vec![
        ("input_rows", input),
        ("input_members", values(&[("digest", &digest)], &[("position", 3)])),
        ("input_sets", values(&[("digest", &digest), ("members", "[3]")], &[])),
    ];
    rows.extend(links.into_iter().map(|mut link| {
        link.insert("digest".into(), TypedValue::Text(digest.clone()));
        ("input_links", link)
    }));
    Inputs(rows)
}

#[test]
fn damaged_input_with_unreadable_owner_is_named_under_input_sets() {
    let mut link = values(&[("scope", "test"), ("key", "k")], &[]);
    link.insert("owner".into(), TypedValue::Blob(vec![0xff]));
    let (_, unread) = link_holders(&damaged_input_with_links(vec![link]), "wt", "a.rs", None).unwrap();
    let rows: Vec<_> = unread.iter().filter(|item| item.key.get(1) == Some(&Some(TypedValue::Text("input_rows".into()))))
        .map(|item| (item.unread.name.as_str(), item.unread.reason.as_str())).collect();
    assert_eq!(rows, [("the store's input sets", "its hash cannot be read")]);
}

#[test]
fn shared_damaged_input_prefers_a_readable_test_over_a_group_and_unkeyable_link() {
    let group = values(&[("scope", "group"), ("owner", "a"), ("key", "k")], &[]);
    let test = values(&[("scope", "test"), ("owner", "z"), ("key", "k")], &[]);
    let mut unkeyable = values(&[("owner", "a"), ("key", "k")], &[]);
    unkeyable.insert("scope".into(), TypedValue::Blob(vec![0xff]));
    let (holders, unread) = link_holders(&damaged_input_with_links(vec![group, test, unkeyable]), "wt", "a.rs", None).unwrap();
    assert_eq!(holders, BTreeSet::from([
        ("group".into(), "a".into(), "k".into()), ("test".into(), "z".into(), "k".into()),
    ]));
    let rows: Vec<_> = unread.iter().filter(|item| item.key.get(1) == Some(&Some(TypedValue::Text("input_rows".into()))))
        .map(|item| (item.unread.name.as_str(), item.unread.reason.as_str())).collect();
    assert_eq!(rows, [("z", "its hash cannot be read")]);
}

#[test]
fn damaged_input_with_unreadable_scope_uses_the_last_fallback() {
    let mut link = values(&[("owner", "build:cargo:x"), ("key", "k")], &[]);
    link.insert("scope".into(), TypedValue::Blob(vec![0xff]));
    let (_, unread) = link_holders(&damaged_input_with_links(vec![link]), "wt", "a.rs", None).unwrap();
    let rows: Vec<_> = unread.iter().filter(|item| item.key.get(1) == Some(&Some(TypedValue::Text("input_rows".into()))))
        .map(|item| (item.unread.name.as_str(), item.unread.reason.as_str())).collect();
    assert_eq!(rows, [("the store's input sets", "its hash cannot be read")]);
}

#[test]
fn matching_positions_does_not_alias_a_blob_position_to_zero() {
    let mut row = values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[]);
    row.insert("position".into(), TypedValue::Blob(vec![0xff]));
    let (positions, damaged, unplaced) =
        super::matching_positions(&Inputs(vec![("input_rows", row)]), "wt", "a.rs", None).unwrap();
    assert!(positions.is_empty(), "{positions:?}");
    assert!(damaged.is_empty(), "{damaged:?}");
    let identity = vec![
        Some(TypedValue::Blob(vec![0xff])), Some(TypedValue::Text("wt".into())),
        Some(TypedValue::Text("a.rs".into())), Some(TypedValue::Text("h".into())),
    ];
    assert_eq!(unplaced, [(identity, "its position cannot be read".to_owned())]);
}

#[test]
fn unplaced_inputs_are_each_named_under_the_best_owner_of_all_missing_positions() {
    use TypedValue::{Blob, Text};
    let (first, second) = (program_hash(b"[4]"), program_hash(b"[5]"));
    let group = ("group", "a", first.as_str());
    let test = ("test", "z", second.as_str());
    for (case, links, expected) in [
        ("several owners", vec![group, test], "z"),
        ("one owner", vec![group], "a"),
        ("no owner", vec![], "the store's input sets"),
    ] {
        let mut rows = vec![
            ("input_members", values(&[("digest", &first)], &[("position", 4)])),
            ("input_members", values(&[("digest", &second)], &[("position", 5)])),
            ("input_sets", values(&[("digest", &first), ("members", "[4]")], &[])),
            ("input_sets", values(&[("digest", &second), ("members", "[5]")], &[])),
        ];
        for (position, hash) in [(0xfe, "h"), (0xff, "h"), (0xfd, "other")] {
            let mut input = values(&[("kind", "wt"), ("name", "a.rs"), ("hash", hash)], &[]);
            input.insert("position".into(), Blob(vec![position]));
            rows.push(("input_rows", input));
        }
        for (scope, owner, digest) in links {
            rows.push(("input_links", values(&[("scope", scope), ("owner", owner), ("key", "k"), ("digest", digest)], &[])));
        }
        let (_, unread) = link_holders(&Inputs(rows), "wt", "a.rs", Some("h")).unwrap();
        let actual: Vec<_> = unread.iter().filter(|item| item.key.get(1) == Some(&Some(Text("input_rows".into()))))
            .map(|item| (item.key[2].clone(), item.unread.name.as_str(), item.unread.reason.as_str())).collect();
        let named = [0xfe, 0xff].map(|position| (Some(Blob(vec![position])), expected, "its position cannot be read"));
        assert_eq!(actual, named, "{case}");
    }
}
