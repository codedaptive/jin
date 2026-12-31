// codechi:test zut
use super::read_links;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};

struct Links(Vec<Values>, &'static [&'static str]);

impl RowStore for Links {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = match table {
            "input_links" => self.0.clone(),
            "registrations" => self.1.iter().map(|key| values(&[("test", "t"), ("key", key)], &[])).collect(),
            other => panic!("unexpected table {other}"),
        };
        Ok(rows.into_iter().map(StorageRow::new).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn read_links_keeps_known_keys_and_names_damage_by_link() {
    use TypedValue::{Int, Null, Text};
    let text = |s: &str| Some(Text(s.into()));
    let identity = vec![text("inputs"), text("input_links"), text("test"), text("t"), text("k")];
    for (case, scope, owner, filter, digest, expected_links, expected_unread) in [
        ("readable", "test", "t", Some("k"), Text("d".into()), vec![("t", "k", Some("d"))], vec![]),
        ("non-text digest", "test", "t", Some("k"), Int(5),
            vec![("t", "k", None)], vec![(identity.clone(), "t", "its digest cannot be read")]),
        ("missing digest", "test", "t", None, Null,
            vec![("t", "k", None)], vec![(identity, "t", "it has no digest")]),
        ("build group", "group", "build:cargo:a", Some("k"), Int(5), vec![("build:cargo:a", "k", None)], vec![(
            vec![text("inputs"), text("input_links"), text("group"), text("build:cargo:a"), text("k")],
            "the cargo build inputs of a", "its digest cannot be read",
        )]),
    ] {
        let mut link = values(&[("scope", scope), ("owner", owner), ("key", "k")], &[]);
        link.insert("digest".into(), digest);
        let (links, unread) = read_links(&Links(vec![link], &[]), scope, owner, filter).unwrap();
        let actual_links: Vec<_> = links.iter().map(|(o, k, d)| (o.as_str(), k.as_str(), d.as_deref())).collect();
        let actual_unread: Vec<_> = unread.iter().map(|item| {
            (item.key.clone(), item.unread.name.as_str(), item.unread.reason.as_str())
        }).collect();
        assert_eq!((actual_links, actual_unread), (expected_links, expected_unread), "{case}");
    }
}

#[test]
fn a_link_with_an_unreadable_key_never_answers_and_is_named_once_in_the_order_of_its_first_missing_key() {
    use TypedValue::{Blob, Int};
    let mut digest_damaged = values(&[("scope", "test"), ("owner", "t"), ("key", "m")], &[]);
    digest_damaged.insert("digest".into(), Int(5));
    let mut key_damaged = values(&[("scope", "test"), ("owner", "t"), ("digest", "d")], &[]);
    key_damaged.insert("key".into(), Blob(vec![0xff]));
    let store = Links(vec![digest_damaged, key_damaged], &["z", "a"]);
    let (of_key, of_digest) = (("t", "its key cannot be read"), ("t", "its digest cannot be read"));
    for (filter, expected_keys, expected_unread) in [
        (None, vec!["a", "m", "z"], vec![of_key, of_digest]),
        (Some("b"), vec!["b"], vec![of_key]),
    ] {
        let (links, unread) = read_links(&store, "test", "t", filter).unwrap();
        let actual_links: Vec<_> = links.iter().map(|(_, key, digest)| (key.as_str(), digest.as_deref())).collect();
        let expected_links: Vec<_> = expected_keys.into_iter().map(|key| (key, None)).collect();
        let actual_unread: Vec<_> = unread.iter()
            .map(|item| (item.unread.name.as_str(), item.unread.reason.as_str()))
            .collect();
        assert_eq!((actual_links, actual_unread), (expected_links, expected_unread), "{filter:?}");
    }
}

#[test]
fn unread_links_put_unkeyable_last() {
    use TypedValue::{Blob, Int};
    let mut unkeyable = values(&[("scope", "test"), ("owner", "t"), ("digest", "d")], &[]);
    unkeyable.insert("key".into(), Blob(vec![0xff]));
    let mut bad_digest = values(&[("scope", "test"), ("owner", "t"), ("key", "a")], &[]);
    bad_digest.insert("digest".into(), Int(5));
    let (_, unread) = read_links(&Links(vec![unkeyable, bad_digest], &[]), "test", "t", None).unwrap();
    let reasons: Vec<_> = unread.iter().map(|item| item.unread.reason.as_str()).collect();
    assert_eq!(reasons, ["its digest cannot be read", "its key cannot be read"]);
}

#[test]
fn unread_links_break_key_ties_by_reason() {
    use TypedValue::{Int, Null};
    let mut bad_digest = values(&[("scope", "test"), ("owner", "t"), ("key", "a")], &[]);
    bad_digest.insert("digest".into(), Int(5));
    let mut missing_digest = bad_digest.clone();
    missing_digest.insert("digest".into(), Null);
    let (_, unread) = read_links(&Links(vec![bad_digest, missing_digest], &[]), "test", "t", None).unwrap();
    let reasons: Vec<_> = unread.iter().map(|item| item.unread.reason.as_str()).collect();
    assert_eq!(reasons, ["it has no digest", "its digest cannot be read"]);
}
