// codechi:test zut
use super::*;
use ccsrv_db::persistence_kit::TypedValue;

fn row(changes: &[(&str, TypedValue)]) -> StorageRow {
    let mut row = StorageRow { values: [
        ("serial".into(), Int(5)),
        ("id".into(), Text("r".into())),
        ("key".into(), Text("code".into())),
        ("outcome".into(), Text("pass".into())),
        ("time".into(), Int(7)),
        ("forgotten".into(), Int(0)),
        ("versions".into(), Int(0)),
    ].into() };
    for (column, value) in changes {
        row.values.insert((*column).into(), value.clone());
    }
    row
}

#[test]
fn unreadable_result_gives_every_reason_the_record_carries() {
    let log = StorageRow::from_pairs([("text", Text("log".into()))]);
    let broken = || Text("broken".into());
    for (case, changes, root_unreadable, expected) in [
        ("readable", vec![], false, None),
        ("cleared", vec![("forgotten", Int(1)), ("time", broken())], false, None),
        ("time and versions", vec![("time", broken()), ("versions", broken())], false, Some("unreadable time; unreadable versions")),
        ("missing version set", vec![("versions", Int(3))], false, Some("no version set")),
        ("version root", vec![], true, Some("its versions cannot be read")),
        ("serial", vec![("serial", broken())], false, Some("its serial cannot be read")),
    ] {
        let found = unreadable_result(&row(&changes), &HashMap::new(), root_unreadable, Some(&log));
        assert_eq!(found.map(|found| found.reason).as_deref(), expected, "{case}");
    }
}
