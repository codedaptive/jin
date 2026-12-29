// codechi:test zut
use super::receipt_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};
use cjin_store::{HeldTest, Receipt};

#[test]
fn receipt_of_reads_both_rows_or_names_every_bad_cell_in_order() {
    let receipt = |complete| Receipt {
        node: "zone:a".into(), level: "zut".into(), code: "c1".into(),
        tests: vec![HeldTest { test: "t".into(), result: "r".into(), outcome: "pass".into() }],
        children: vec!["child".into()],
        files: [("a".into(), "h".into())].into(),
        outside: [("b".into(), "j".into())].into(),
        complete,
    };
    let mut failures = Vec::new();
    for (changes, expected) in [
        (vec![("complete", Int(0))], Ok(receipt(false))),
        (vec![("complete", Int(1))], Ok(receipt(true))),
        (vec![("node", Blob(vec![1]))], Err("its node cannot be read")),
        (vec![("level", Null)], Err("it has no level")),
        (vec![("code", Int(2))], Err("its code cannot be read")),
        (vec![("tests", Text("[".into()))], Err("its tests cannot be parsed")),
        (vec![("children", Text("[".into()))], Err("its children cannot be parsed")),
        (vec![("files", Text("[".into()))], Err("its files cannot be parsed")),
        (vec![("outside", Blob(vec![1]))], Err("its outside hashes cannot be read")),
        (vec![("complete", Int(7))], Err("its complete flag cannot be read")),
        (vec![("complete", Blob(vec![1]))], Err("its complete flag cannot be read")),
        (vec![("complete", Null)], Err("it has no complete flag")),
        (vec![("files", Null), ("tests", Text("[".into()))], Err("its tests cannot be parsed; it has no files")),
    ] {
        let mut row = StorageRow { values: [
            ("node".into(), Text("zone:a".into())), ("level".into(), Text("zut".into())), ("code".into(), Text("c1".into())),
            ("tests".into(), Text(r#"[{"test":"t","result":"r","outcome":"pass"}]"#.into())),
            ("children".into(), Text(r#"["child"]"#.into())),
        ].into() };
        let mut state = StorageRow { values: [
            ("files".into(), Text(r#"{"a":"h"}"#.into())), ("outside".into(), Text(r#"{"b":"j"}"#.into())),
            ("complete".into(), Int(1)),
        ].into() };
        for &(column, ref value) in &changes {
            *row.values.get_mut(column).or_else(|| state.values.get_mut(column)).unwrap() = value.clone();
        }
        let actual = receipt_of(&row, &state);
        if actual != expected.map_err(str::to_owned) {
            failures.push((changes, actual));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
