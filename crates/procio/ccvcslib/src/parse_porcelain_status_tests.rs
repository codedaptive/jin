use crate::parse_porcelain_status::parse_porcelain_status;

#[test]
fn unit_a_ordinary_and_untracked_paths_are_relative_to_prefix() {
    let status = "1 .M N... 100644 100644 100644 abc def sub/changed file\0? sub/new file\0";
    assert_eq!(parse_porcelain_status(status, "sub/"), vec!["changed file", "new file"]);
}

#[test]
fn unit_a_rename_includes_from_before_to() {
    let status = "2 R. N... 100644 100644 100644 abc def R100 sub/new name\0sub/old name\0";
    assert_eq!(parse_porcelain_status(status, "sub/"), vec!["old name", "new name"]);
}

#[test]
fn unit_a_unmerged_path_is_the_eleventh_field() {
    let status = "u UU N... 100644 100644 100644 100644 aaa bbb ccc sub/conflict name\0";
    assert_eq!(parse_porcelain_status(status, "sub/"), vec!["conflict name"]);
}

#[test]
fn unit_a_keeps_only_first_occurrence_and_drops_empty_and_outside_prefix() {
    let status = "? sub/a\0? elsewhere/b\0? sub/\0? sub/a\0? sub/b\0";
    assert_eq!(parse_porcelain_status(status, "sub/"), vec!["a", "b"]);
}

#[test]
fn unit_a_empty_prefix_keeps_root_relative_paths() {
    assert_eq!(parse_porcelain_status("? dir/a\0? b\0", ""), vec!["dir/a", "b"]);
}
