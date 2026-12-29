// codechi:test zut
use super::{judged_output, observations};
use crate::calls::unmet::LEFT_AS_IT_IS;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue::{self, Blob, Int, Text}};
use cjin_store::UnreadKind;

struct Linked(TypedValue, TypedValue);

impl RowStore for Linked {
    fn query(&self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        Ok(match table {
            "observations" => [(5, "r5"), (6, "r6")].map(|(serial, id)| StorageRow::new(values(
                &[("test", "a"), ("id", id), ("key", "code"), ("outcome", "pass")],
                &[("serial", serial), ("time", 7), ("forgotten", 0), ("versions", 7)],
            ))).into(),
            "version_sets" => {
                let mut set = values(&[("root", ".")], &[("id", 7)]);
                set.insert("runner".into(), self.0.clone());
                set.insert("tools".into(), self.1.clone());
                vec![StorageRow::new(set)]
            }
            "outputs" => [5, 6].map(|serial| StorageRow::new(values(&[("text", "")], &[("serial", serial)]))).into(),
            other => panic!("unexpected table {other}"),
        })
    }
    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn observations_split_jin_build_sets_from_unreadable_sets() {
    let named = |reason: &str| vec![(
        vec![Some(Text("stored".into())), Some(Text("version_sets".into())), Some(Int(7))],
        UnreadKind::StoredRecord { meaning: LEFT_AS_IT_IS },
        "the store's version sets".to_string(),
        reason.to_string(),
    )];
    let current = Some((("cargo".to_string(), ".".to_string()), 7));
    let build = r#"[["cjin","BUILD"]]"#;
    let mut failed = Vec::new();
    for (case, runner, tools, expected, made, missing) in [
        ("Jin build set", Text("".into()), build, Vec::new(), None, None),
        ("unreadable runner", Blob(vec![0]), "[]", named("unreadable runner"), None, None),
        ("named runner with unreadable tools", Text("cargo".into()), "not json", named("unreadable tools"), None, None),
        ("Jin build set with unreadable tools", Text("".into()), "not json", named("unreadable tools"), None, Some("unreadable tools")),
        ("named runner", Text("cargo".into()), "[]", Vec::new(), current, None),
    ] {
        let mut unread = Vec::new();
        let store = Linked(runner, Text(tools.into()));
        let (results, _, _, unreadable) = observations(&store, "a", &mut unread).unwrap();
        let found: Vec<_> = unread.into_iter().map(|unmet| (unmet.key, unmet.unread.kind, unmet.unread.name, unmet.unread.reason)).collect();
        let missing = missing.map(String::from);
        let unreadable: Vec<_> = unreadable.into_iter().map(|row| (row.serial, row.reason)).collect();
        let lost: Vec<_> = missing.iter().flat_map(|reason| [5, 6].map(|serial| (Some(Int(serial)), reason.clone()))).collect();
        let results: Vec<_> = results.into_iter().map(|result| (result.serial, result.made, result.unread)).collect();
        if found != expected
            || unreadable != lost
            || results != [(5, made.clone(), missing.clone()), (6, made, missing)]
        {
            failed.push((case, found, unreadable, results));
        }
    }
    assert!(failed.is_empty(), "(case, named, unreadable, results): {failed:#?}");
}

#[test]
fn an_absent_output_row_is_no_output_and_a_damaged_one_is_an_error() {
    for (case, row, expected) in [
        ("absent row", None, Ok(None)),
        ("text", Some(StorageRow::from_pairs([("text", Text("log".into()))])), Ok(Some("log"))),
        ("blob", Some(StorageRow::from_pairs([("text", Blob(vec![0]))])), Err("its output cannot be decoded")),
        ("row without text", Some(StorageRow::from_pairs([("serial", Text("1".into()))])), Err("its output cannot be decoded")),
    ] {
        assert_eq!(judged_output(row.as_ref()), expected.map(|text| text.map(String::from)).map_err(String::from), "{case}");
    }
}
