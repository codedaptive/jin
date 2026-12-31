// codechi:test zut
use super::{digested_rows, RowStore, TableDeclaration, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, StoragePredicate, StorageResult, StorageRow, TypedValue::{Blob, Text}};
use cjin_rows::{env_digest, ABSENT};

struct OneRow(Values);

impl RowStore for OneRow {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        Ok(vec![StorageRow::new(self.0.clone())])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn set_aside_digests_every_value_from_its_bytes() {
    let env = |value| Values::from([("name".into(), Text("LANG".into())), ("value".into(), value)]);
    let blob = env(Blob(vec![0xff]));
    let abc = env(Text("abc".into()));
    for (table, column, row, expected) in [
        ("receipt_caller_env", "value", blob.clone(), vec![(blob, Text(env_digest(Some(&[0xff]))))]),
        ("receipt_caller_env", "value", abc.clone(), vec![(abc, Text(env_digest(Some(b"abc"))))]),
        ("receipt_caller_env", "value", env(Text(ABSENT.into())), vec![]),
        ("receipt_caller_env", "value", env(Blob(ABSENT.as_bytes().to_vec())), vec![]),
        ("input_blocks", "data", Values::from([("data".into(), Blob(vec![0xff]))]), vec![]),
        ("crate_builds", "reads", Values::from([("reads".into(), Blob(br#"[["env","LANG","-"]]"#.to_vec()))]), vec![]),
    ] {
        let store = OneRow(row);
        let declaration = TableDeclaration::new(table, vec![], vec![]);
        assert_eq!(digested_rows(&store, &declaration, column, None).unwrap(), expected, "{table}: {:?}", store.0);
    }
}
