use crate::parse_staged_entries::parse_staged_entries;

#[test]
fn unit_a_preserves_paths_and_entry_order() {
    let input = "H 100644 abc 0\tsrc/a b.rs\0H 100755 fed 0\tcafé\tfile\0";
    assert_eq!(
        parse_staged_entries(input),
        vec![
            ("src/a b.rs".to_string(), false, false),
            ("café\tfile".to_string(), false, false),
        ]
    );
}

#[test]
fn unit_a_skips_entries_without_tabs() {
    assert_eq!(
        parse_staged_entries("\0invalid\0H 100644 abc 0\tvalid\0also invalid\0\0"),
        vec![("valid".to_string(), false, false)]
    );
}

#[test]
fn unit_a_marks_s_but_not_h_as_skip_worktree() {
    assert_eq!(
        parse_staged_entries("S 100644 abc 0\tgone.txt\0H 100644 def 0\tpresent.txt\0"),
        vec![
            ("gone.txt".to_string(), false, true),
            ("present.txt".to_string(), false, false),
        ]
    );
}

#[test]
fn unit_a_detects_gitlink_mode_after_tag() {
    assert_eq!(
        parse_staged_entries("H 160000 def 0\tmodules/lib\0"),
        vec![("modules/lib".to_string(), true, false)]
    );
}

#[test]
fn unit_a_marks_skip_worktree_gitlink_with_both_flags() {
    assert_eq!(
        parse_staged_entries("S 160000 def 0\tmodules/lib\0"),
        vec![("modules/lib".to_string(), true, true)]
    );
}

#[test]
fn unit_a_other_tags_are_not_skip_worktree() {
    assert_eq!(
        parse_staged_entries(
            "M 100644 abc 0\tm\0R 100644 abc 0\tr\0C 100644 abc 0\tc\0K 100644 abc 0\tk\0? 100644 abc 0\tunknown\0"
        ),
        vec![
            ("m".to_string(), false, false),
            ("r".to_string(), false, false),
            ("c".to_string(), false, false),
            ("k".to_string(), false, false),
            ("unknown".to_string(), false, false),
        ]
    );
}
