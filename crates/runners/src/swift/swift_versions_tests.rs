use std::collections::BTreeMap;

use super::swift_versions::swift_versions;

/// A case: its label, swift's `--version` answer, and the versions expected.
type Row<'a> = (&'a str, Option<&'a str>, &'a [(&'a str, &'a str)]);

#[test]
fn records_swifts_version_or_unreadable() {
    let rows: &[Row] = &[
        ("answers", Some("Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9)\n"), &[("swift", "6.4.2")]),
        ("could not be run", None, &[("swift", "(unreadable)")]),
        ("does not parse", Some("command not found\n"), &[("swift", "(unreadable)")]),
    ];
    for (label, answer, expected) in rows {
        // Any other tool answers with a version, so an entry for one would show.
        let ask = |tool: &str| if tool == "swift" { answer.map(str::to_string) } else { Some("Swift version 1.0".into()) };
        let expected: BTreeMap<String, String> =
            expected.iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect();
        assert_eq!(swift_versions(&ask), expected, "{label}");
    }
}
