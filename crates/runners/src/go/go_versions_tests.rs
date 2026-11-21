use std::cell::RefCell;
use std::collections::BTreeMap;

use super::go_versions::go_versions;
use super::parse_go_version_tests::GO_VERSION;

/// (what asking go gives, the versions expected).
type Row<'a> = (Option<&'a str>, &'a [(&'a str, &'a str)]);

#[test]
fn go_versions_asks_go_alone_and_keeps_its_version() {
    let rows: [Row<'_>; 2] = [(Some(GO_VERSION), &[("go", "1.27.3")]), (None, &[])];
    for (answer, expected) in rows {
        let asked = RefCell::new(Vec::new());
        let ask = |tool: &str| {
            asked.borrow_mut().push(tool.to_string());
            answer.map(str::to_string)
        };
        let expected: BTreeMap<String, String> =
            expected.iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect();
        assert_eq!(go_versions(&ask), expected, "{answer:?}");
        assert_eq!(asked.into_inner(), vec!["go"], "{answer:?}");
    }
}
