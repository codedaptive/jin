use super::set_members;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::program_hash;

struct Set(Option<TypedValue>);

impl RowStore for Set {
    fn query_projected(
        &self, table: &str, columns: &[&str], _: Option<&StoragePredicate>, _: &[OrderClause], limit: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_sets");
        assert_eq!(columns, &["members"]);
        assert_eq!(limit, Some(1));
        Ok(self.0.iter().map(|cell| StorageRow::new(Values::from([("members".into(), cell.clone())]))).collect())
    }

    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> { unreachable!() }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn set_members_requires_text_matching_the_digest() {
    use TypedValue::{Blob, Text};
    let digest = program_hash(b"[7,2]");
    for (case, members, expected) in [
        ("missing row", None, None),
        ("non-text members", Some(Blob(b"[7,2]".to_vec())), None),
        ("wrong digest", Some(Text("[2,7]".into())), None),
        ("matching digest", Some(Text("[7,2]".into())), Some(vec![7, 2])),
    ] {
        assert_eq!(set_members(&Set(members), &digest).unwrap(), expected, "{case}");
    }
}
