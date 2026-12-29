use super::SetCache;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::{program_hash, Row};

struct Set {
    kind: TypedValue,
    links: Vec<Values>,
}

impl RowStore for Set {
    fn query_projected(
        &self, table: &str, columns: &[&str], _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "input_links" {
            assert_eq!(columns, &["owner", "digest"]);
            assert!(matches!(self.kind, TypedValue::Blob(_)));
            return Ok(self.links.iter().cloned().map(StorageRow::new).collect());
        }
        assert_eq!((table, columns), ("input_sets", &["members"][..]));
        Ok(vec![StorageRow::new(values(&[("members", "[3]")], &[]))])
    }

    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_rows");
        let mut row = values(&[("name", "file"), ("hash", "hash")], &[("position", 3)]);
        row.insert("kind".into(), self.kind.clone());
        Ok(vec![StorageRow::new(row)])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn rows_require_readable_input_rows() {
    use TypedValue::{Blob, Int, Text};
    let digest = program_hash(b"[3]");
    let link = |owner: &str, hash: &str| values(&[("owner", owner), ("digest", hash)], &[]);
    let shared = vec![link("z", &digest), link("a", &digest), link("0", &program_hash(b"[4]"))];
    let damaged = Blob(vec![0xff]);
    for (case, kind, links, swept, expected, owner) in [
        ("readable", Text("wt".into()), vec![], None, Some(vec![Row::new("wt", "file", "hash")]), None),
        ("blob kind", damaged.clone(), vec![], None, None, Some("the store's input sets")),
        ("first verified test", damaged.clone(), shared, None, None, Some("a")),
        ("swept test", damaged.clone(), vec![], Some("b"), None, Some("b")),
        ("unlinked set", damaged, vec![], Some("?"), None, Some("the store's input sets")),
    ] {
        let mut unread = Vec::new();
        let actual = SetCache::default().load(&Set { kind, links }, &digest, swept, &mut unread).unwrap();
        assert_eq!(actual.map(|rows| rows.to_vec()), expected, "{case}");
        let Some(owner) = owner else {
            assert!(unread.is_empty(), "{case}");
            continue;
        };
        assert_eq!(unread.len(), 1, "{case}");
        assert_eq!(unread[0].key, vec![
            Some(Text("inputs".into())), Some(Text("input_rows".into())), Some(Int(3)),
            Some(Blob(vec![0xff])), Some(Text("file".into())), Some(Text("hash".into())),
        ], "{case}");
        assert_eq!(unread[0].unread.name, owner, "{case}");
        assert_eq!(unread[0].unread.reason, "its kind cannot be read", "{case}");
    }
}
