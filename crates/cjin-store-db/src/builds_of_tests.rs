// codechi:test zut
use super::build;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};

#[test]
fn build_from_version_set() {
    let tools = || Text(r#"[["rustc","1"],["cjin","b"]]"#.into());
    for (label, runner, pairs, expected) in [
        ("build", Text("".into()), tools(), Ok(Some("b".into()))),
        ("missing pair", Text("".into()), Text(r#"[["rustc","1"]]"#.into()), Err("no cjin pair".into())),
        ("runner set", Text("cargo".into()), tools(), Ok(None)),
        ("invalid json", Text("".into()), Text("not json".into()), Err("unreadable tools".into())),
        ("non-text tools", Text("".into()), Int(1), Err("unreadable tools".into())),
        ("invalid runner", Int(1), tools(), Err("unreadable runner".into())),
    ] {
        let row = StorageRow {
            values: [("runner".into(), runner), ("tools".into(), pairs)].into(),
        };
        assert_eq!(build(&row), expected, "{label}");
    }
}
