use std::collections::BTreeMap;

use super::pytest_versions::pytest_versions;

#[test]
fn records_pytest_alone_and_unreadable_when_it_gives_no_version() {
    let rows = [
        ("pytest's version", Some("pytest 9.1.1\n"), BTreeMap::from([("pytest".to_string(), "9.1.1".to_string())])),
        ("could not be run", None, BTreeMap::from([("pytest".to_string(), "(unreadable)".to_string())])),
        (
            "not installed for -m",
            Some("/usr/bin/python3: No module named pytest\n"),
            BTreeMap::from([("pytest".to_string(), "(unreadable)".to_string())]),
        ),
    ];
    for (case, output, expected) in rows {
        let ask = |tool: &str| (tool == "pytest").then(|| output.map(str::to_string)).flatten();
        assert_eq!(pytest_versions(&ask), expected, "{case}");
    }
}
