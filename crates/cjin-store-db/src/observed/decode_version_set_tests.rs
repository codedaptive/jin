// codechi:test zut
use super::decode_version_set;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};

#[test]
fn decodes_the_runner_and_the_build_apart() {
    let text = |value: &str| Some(Text(value.into()));
    let pairs = || text(r#"[["rustc","1"],["cjin","b"]]"#);
    let bad_runner = || Err("unreadable runner".to_string());
    let bad_tools = || Err("unreadable tools".to_string());
    for (label, runner, tools, expected_runner, expected_build) in [
        ("jin build set", text(""), pairs(), Ok(""), Ok(Some("b".to_string()))),
        ("empty cjin build", text(""), text(r#"[["cjin",""]]"#), Ok(""), Ok(Some(String::new()))),
        ("no cjin pair", text(""), text(r#"[["rustc","1"]]"#), Ok(""), Ok(None)),
        ("runner set", text("cargo"), pairs(), Ok("cargo"), Ok(None)),
        ("invalid json", text(""), text("not json"), Ok(""), bad_tools()),
        ("non-text tools", text("cargo"), Some(Int(1)), Ok("cargo"), bad_tools()),
        ("absent tools", text(""), None, Ok(""), bad_tools()),
        ("non-text runner", Some(Int(1)), pairs(), bad_runner(), Ok(None)),
        ("absent runner", None, pairs(), bad_runner(), Ok(None)),
        ("both unreadable", Some(Int(1)), text("not json"), bad_runner(), bad_tools()),
    ] {
        let row = StorageRow {
            values: [("runner", runner), ("tools", tools)].into_iter()
                .filter_map(|(column, value)| value.map(|value| (column.to_string(), value)))
                .collect(),
        };
        assert_eq!(decode_version_set(&row), (expected_runner, expected_build), "{label}");
    }
}
