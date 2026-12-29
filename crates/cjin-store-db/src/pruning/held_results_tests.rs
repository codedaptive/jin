// codechi:test zut
use super::held_results;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow,
    TypedValue::{self, Blob, Null, Text},
};
use cjin_store::{Unread, UnreadKind};

struct Linked {
    link: TypedValue,
    node: TypedValue,
    tests: TypedValue,
    state_id: Option<TypedValue>,
    caller_env: Option<TypedValue>,
}

impl RowStore for Linked {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let (mut row, cells) = match table {
            "holds" => return Ok(vec![]),
            "receipt_states" => {
                let Some(id) = &self.state_id else { return Ok(vec![]) };
                let texts = [("node", "zone:a"), ("level", "zut"), ("files", "{}"), ("outside", "{}")];
                (values(&texts, &[("complete", 1)]), vec![("id", id)])
            }
            "receipt_tests" => (values(&[("test", "t1")], &[]), vec![("receipt", &self.link)]),
            "receipt_caller_env" => {
                let Some(value) = &self.caller_env else { return Ok(vec![]) };
                (values(&[("receipt", "r1"), ("name", "ENV")], &[]), vec![("value", value)])
            }
            "receipts" => (
                values(&[("id", "r1"), ("level", "zut"), ("code", "c1"), ("children", "[]")], &[]),
                vec![("node", &self.node), ("tests", &self.tests)],
            ),
            _ => panic!("{table}"),
        };
        row.extend(cells.into_iter().map(|(column, cell)| (column.to_owned(), cell.clone())));
        Ok(vec![StorageRow::new(row)])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn only_readable_receipts_hold_results() {
    let entries = r#"[{"test":"t1","result":"result-1","outcome":"pass"},{"test":"t2","result":"result-2","outcome":"pass"}]"#;
    let entries = || Text(entries.into());
    let id = || Text("r1".into());
    let node = || Text("zone:a".into());
    let blob = || Blob(vec![1, 2]);
    let mut failures = Vec::new();
    for (case, link, node, tests, state_id, expected_held, expected_unread) in [
        ("readable", id(), node(), entries(), Some(id()), vec!["result-1"], None),
        ("blob link", blob(), node(), entries(), Some(id()), vec![], Some((blob(), "? ? ?", "its id cannot be read"))),
        ("bad JSON tests", id(), node(), Text("[{".into()), Some(id()), vec![], Some((id(), "zone:a zut c1", "its tests cannot be parsed"))),
        ("blob tests", id(), node(), blob(), Some(id()), vec![], Some((id(), "zone:a zut c1", "its tests cannot be read"))),
        ("no tests", id(), node(), Null, Some(id()), vec![], Some((id(), "zone:a zut c1", "it has no tests"))),
        ("blob node", id(), blob(), entries(), Some(id()), vec![], Some((id(), "? zut c1", "its node cannot be read"))),
        ("no states row", id(), node(), entries(), None, vec![], Some((id(), "zone:a zut c1", "it has no file states"))),
        ("no states row, bad JSON tests", id(), node(), Text("[{".into()), None, vec![], Some((id(), "zone:a zut c1", "it has no file states"))),
        ("blob state id", id(), node(), entries(), Some(blob()), vec![], Some((id(), "zone:a zut c1", "it has no file states"))),
        ("int caller env", id(), node(), entries(), Some(id()), vec![], Some((id(), "zone:a zut c1", "its caller environment value cannot be read"))),
    ] {
        let mut unread = Vec::new();
        let caller_env = (case == "int caller env").then_some(TypedValue::Int(1));
        let held = held_results(&Linked { link, node, tests, state_id, caller_env }, "t1", &mut unread).unwrap();
        let actual_held: Vec<&str> = held.iter().map(String::as_str).collect();
        if actual_held != expected_held {
            failures.push(format!("{case}: held {actual_held:?}, expected {expected_held:?}"));
        }
        let expected_unread: Vec<_> = expected_unread.into_iter().map(|(cell, name, reason)| (
            vec![Some(Text("receipts".into())), Some(cell)],
            Unread { kind: UnreadKind::Receipt, name: name.into(), reason: reason.into() },
        )).collect();
        let actual_unread: Vec<_> = unread.into_iter().map(|item| (item.key, item.unread)).collect();
        if actual_unread != expected_unread {
            failures.push(format!("{case}: unread {actual_unread:?}, expected {expected_unread:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
