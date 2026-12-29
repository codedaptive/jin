use super::unreadable_sets;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::program_hash;
use std::collections::BTreeSet;

struct Sets(Vec<Values>);

impl RowStore for Sets {
    fn query_projected(
        &self, table: &str, columns: &[&str], _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "input_links" {
            assert_eq!(columns, &["owner", "digest"]);
            return Ok(self.0.iter().cloned().map(StorageRow::new).collect());
        }
        assert_eq!(table, "input_sets");
        let mut bad = values(&[("members", "[3]")], &[]);
        bad.insert("digest".into(), TypedValue::Blob(vec![0xff]));
        let good = values(&[("digest", &program_hash(b"[3]")), ("members", "[3]")], &[]);
        if columns == ["digest"] {
            Ok(vec![StorageRow::new(bad), StorageRow::new(good)])
        } else {
            assert_eq!(columns, &["digest", "members"]);
            Ok(vec![StorageRow::new(good)])
        }
    }

    fn count(&self, table: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        assert_eq!(table, "input_rows");
        Ok(1)
    }
    fn query(&self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>) -> StorageResult<Vec<StorageRow>> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn unreadable_sets_skips_a_digest_that_is_not_text() {
    use TypedValue::{Blob, Text};
    let link = |owner: &str| Values::from([("owner".into(), Text(owner.into())), ("digest".into(), Blob(vec![0xff]))]);
    for (owners, expected) in [(vec![], "the store's input sets"), (vec!["z", "a"], "a")] {
        let mut unread = Vec::new();
        let sets = Sets(owners.into_iter().map(link).collect());
        assert_eq!(unreadable_sets(&sets, &mut unread).unwrap(), BTreeSet::new());
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].key, vec![Some(Text("inputs".into())), Some(Text("input_sets".into())), Some(Blob(vec![0xff]))]);
        assert_eq!(unread[0].unread.name, expected);
        assert_eq!(unread[0].unread.reason, "its digest cannot be read");
    }
}
