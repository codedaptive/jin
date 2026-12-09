// The outputs are `node --version`'s (`v<version>`) and `vitest --version`'s
// (`vitest/<version> <platform>-<arch> node-v<version>`) as each prints them; `npx vitest --version` prints the same.

use std::collections::BTreeMap;

use super::vitest_versions::vitest_versions;

/// One case: its name, node's and vitest's version output, and the versions expected.
type Row<'a> = (&'a str, Option<&'a str>, Option<&'a str>, &'a [(&'a str, &'a str)]);

#[test]
fn records_both_tools_and_unreadable_for_one_that_does_not_parse() {
    let rows: [Row; 5] = [
        (
            "both parse",
            Some("v26.12.0\n"),
            Some("vitest/4.1.12 darwin-arm64 node-v26.12.0\n"),
            &[("node", "26.12.0"), ("vitest", "4.1.12")],
        ),
        ("vitest 3", Some("v22.11.0\n"), Some("vitest/3.2.4 linux-x64 node-v22.11.0\n"), &[
            ("node", "22.11.0"),
            ("vitest", "3.2.4"),
        ]),
        ("node missing", None, Some("vitest/4.1.12 darwin-arm64 node-v26.12.0\n"), &[
            ("node", "(unreadable)"),
            ("vitest", "4.1.12"),
        ]),
        ("vitest missing", Some("v26.12.0\n"), None, &[
            ("node", "26.12.0"),
            ("vitest", "(unreadable)"),
        ]),
        ("garbage", Some("command not found: node\n"), Some("vitest/next linux-x64\nvitest/4.1.12\n"), &[
            ("node", "(unreadable)"),
            ("vitest", "(unreadable)"),
        ]),
    ];
    for (case, node, vitest, expected) in rows {
        let ask = |tool: &str| match tool {
            "node" => node.map(str::to_string),
            "vitest" => vitest.map(str::to_string),
            _ => None,
        };
        let expected: BTreeMap<String, String> =
            expected.iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect();
        assert_eq!(vitest_versions(&ask), expected, "{case}");
    }
}
