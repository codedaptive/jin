// codechi:test zut
use crate::left_out_root::left_out_root;
use std::collections::BTreeSet;

#[test]
fn a_root_is_left_out_when_it_is_a_left_out_file_or_folder() {
    let paths = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let left_out = paths(&["v2/tests/a.py", "v2/tests/b.py", "half/x.py"]);
    let folders = paths(&["v2", "v2/tests"]);
    for (label, root, expected) in [
        ("left-out folder", "v2/tests", true),
        ("with a trailing slash", "v2/tests/", true),
        ("a left-out file", "v2/tests/a.py", true),
        ("partly present", "half", false),
        ("present", "lib", false),
    ] {
        assert_eq!(left_out_root(root, &left_out, &folders), expected, "{label}");
    }
}
