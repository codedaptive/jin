// codechi:test zut
use super::unreadable_kind_of::unreadable_kind_of;
use cjin_report::{unreadable_line, UnreadableKind};
use std::collections::BTreeSet;

#[test]
fn a_file_the_runner_refused_is_uncollected_and_any_other_is_a_test_file() {
    let file = "sample/test_a.py";
    let set = |names: &[&str]| names.iter().map(|name| (*name).to_string()).collect::<BTreeSet<String>>();
    let mut failed = Vec::new();
    for (label, carried, kind, line) in [
        ("carried by the runner", set(&[file]), UnreadableKind::Uncollected, None),
        ("met only by Jin's own read", set(&["sample/test_b.py"]), UnreadableKind::TestFile, None),
        ("carried, the line", set(&[file]), UnreadableKind::Uncollected,
            Some("sample/test_a.py is unreadable, so its tests are unknown and none of them run; the tests that depend on it: py:a, py:b.")),
    ] {
        let found = unreadable_kind_of(file, &carried);
        if found != kind {
            failed.push(format!("{label}: {found:?}"));
        }
        if let Some(line) = line {
            let said = unreadable_line(&found, file, &set(&["py:b", "py:a"]));
            if said != line {
                failed.push(format!("{label}: {said}"));
            }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
