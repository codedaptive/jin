// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};

#[test]
fn lookup_in_sets_up_rows_only_for_requested_files() {
    let temp = tempfile::tempdir().unwrap();
    let file = "src/example.rs".to_string();
    for (case, files, expected) in [
        ("one file", vec![&file], Err(unresolved_fault())),
        ("no files", vec![], Ok((vec![], 0))),
    ] {
        assert_eq!(super::lookup_in(unresolved(temp.path()), &files, None), expected, "{case}");
    }
}
