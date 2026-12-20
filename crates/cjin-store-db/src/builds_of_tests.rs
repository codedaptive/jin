// codechi:test zut
use super::build;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};

#[test]
fn build_from_version_set() {
    let tools = r#"[["rustc","1"],["cjin","b"]]"#;
    for (label, runner, pairs, expected) in [
        ("build", Text("".into()), tools, Ok(Some("b"))),
        ("missing pair", Text("".into()), r#"[["rustc","1"]]"#, Err("version set 7: no cjin pair")),
        ("runner set", Text("cargo".into()), tools, Ok(None)),
        ("invalid json", Text("".into()), "not json", Err("unreadable tools")),
        ("invalid runner", Int(1), tools, Err("runner is not text")),
    ] {
        let row = StorageRow {
            values: [("runner".into(), runner), ("tools".into(), Text(pairs.into()))].into(),
        };
        match (build(7, &row), expected) {
            (Ok(actual), Ok(want)) => assert_eq!(actual.as_deref(), want, "{label}"),
            (Err(why), Err(token)) => assert!(why.contains(token), "{label}: {why}"),
            (actual, want) => panic!("{label}: got {actual:?}, expected {want:?}"),
        }
    }
}
