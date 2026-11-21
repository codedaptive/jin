use super::tool_versions::tool_versions;
use crate::record::adhoc_check;
use checks::Check;
use std::collections::BTreeMap;

fn check_with(runner: Option<&str>) -> Check {
    Check { runner: runner.map(str::to_string), ..adhoc_check(&["make".to_string(), "test".to_string()]) }
}

/// A row: its name, the check's runner, what `cargo --version` printed, and the tools expected.
type Row = (&'static str, Option<&'static str>, Option<&'static str>, BTreeMap<String, String>);

#[test]
fn tool_versions_reads_cargo_alone() {
    let cargo_says = "cargo 1.83.0 (5ffbef321 2024-10-29)\n";
    let rows: Vec<Row> = vec![
        ("cargo's version", Some("cargo"), Some(cargo_says), BTreeMap::from([("cargo".into(), "1.83.0".into())])),
        ("cargo could not be run", Some("cargo"), None, BTreeMap::new()),
        ("cargo printed no version", Some("cargo"), Some("error: no such command\n"), BTreeMap::new()),
        ("another runner", Some("pytest"), Some(cargo_says), BTreeMap::new()),
        ("no runner", None, Some(cargo_says), BTreeMap::new()),
    ];
    for (name, runner, output, expected) in rows {
        let asked = |tool: &str| (tool == "cargo").then(|| output.map(str::to_string)).flatten();
        assert_eq!(tool_versions(&check_with(runner), &asked), expected, "{name}");
    }
}
