// codechi:test zut
use super::builds_of;
use crate::support::predicates::Values;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue::{Int, Text}};

struct Versions;

impl RowStore for Versions {
    fn query(
        &self, _: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let cjin = r#"[["cjin","b"]]"#;
        Ok([
            (1, Text("".into()), cjin),
            (2, Int(1), cjin),
            (3, Int(1), "not json"),
            (4, Text("cargo".into()), "not json"),
        ]
        .map(|(id, runner, tools)| StorageRow {
            values: [("id".into(), Int(id)), ("runner".into(), runner), ("tools".into(), Text(tools.into()))].into(),
        })
        .into())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn an_unreadable_runner_is_named_before_the_build() {
    let builds = builds_of(&Versions, &[1, 2, 3, 4].into()).unwrap();
    for (id, expected) in [
        (1, Ok(Some("b".to_string()))),
        (2, Err("unreadable runner".to_string())),
        (3, Err("unreadable runner".to_string())),
        (4, Err("unreadable tools".to_string())),
    ] {
        assert_eq!(builds[&id], expected, "set {id}");
    }
}
