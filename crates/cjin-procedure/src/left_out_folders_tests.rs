// codechi:test zut
use crate::left_out_folders::left_out_folders;
use std::collections::BTreeSet;

#[test]
fn keeps_only_wholly_left_out_ancestors_below_root() {
    let paths = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    for (label, left_out, tracked, expected) in [
        ("mixed parent", paths(&["a/data/x.py", "a/data/y.py"]),
            paths(&["a/data/x.py", "a/data/y.py", "a/src.py"]), paths(&["a/data"])),
        ("partial folder", paths(&["a/x.py"]), paths(&["a/x.py", "a/y.py"]), paths(&[])),
        ("root", paths(&["x.py"]), paths(&["x.py"]), paths(&[])),
        ("nested", paths(&["a/b/c.py"]), paths(&["a/b/c.py"]), paths(&["a", "a/b"])),
        ("nothing left out", paths(&[]), paths(&["a/x.py"]), paths(&[])),
    ] {
        assert_eq!(left_out_folders(&left_out, &tracked), expected, "{label}");
    }
}
