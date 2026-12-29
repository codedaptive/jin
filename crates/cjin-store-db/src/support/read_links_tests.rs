// codechi:test zut
use super::read_links;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};

struct Links(Values);

impl RowStore for Links {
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
        let (links, unread) = read_links(&Links(link), scope, owner, filter).unwrap();
        let actual_links: Vec<_> = links.iter().map(|(o, k, d)| (o.as_str(), k.as_str(), d.as_deref())).collect();
        let actual_unread: Vec<_> = unread.iter().map(|item| {
            (item.key.clone(), item.unread.name.as_str(), item.unread.reason.as_str())
        }).collect();
        assert_eq!((actual_links, actual_unread), (expected_links, expected_unread), "{case}");
    }
}
