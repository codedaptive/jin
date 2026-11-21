use super::{parse_ls_tree, TreeEntry};
use crate::entries::EntriesError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const C: &str = "1f7391f92b6a3792204e07e99f71f643cc35e7e1";
const D: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

fn entry(mode: &str, oid: &str, path: &str) -> TreeEntry {
    TreeEntry { mode: mode.into(), oid: oid.into(), path: path.into() }
}

#[test]
fn reads_file_exec_link_and_gitlink_records_in_order() {
    let out = format!(
        "100644 blob {A}\tsrc/a.rs\0100755 blob {B}\tbin/run\0120000 blob {C}\tlink\0160000 commit {D}\tsub\0"
    );
    assert_eq!(
        parse_ls_tree(out.as_bytes()).unwrap(),
        vec![
            entry("100644", A, "src/a.rs"),
            entry("100755", B, "bin/run"),
            entry("120000", C, "link"),
            entry("160000", D, "sub"),
        ]
    );
}

#[test]
fn keeps_spaces_and_unicode_in_paths() {
    let out = format!("100644 blob {A}\tdocs/my notes.txt\0100644 blob {B}\tsrc/naïve_日本.rs\0");
    assert_eq!(
        parse_ls_tree(out.as_bytes()).unwrap(),
        vec![entry("100644", A, "docs/my notes.txt"), entry("100644", B, "src/naïve_日本.rs")]
    );
}

#[test]
fn a_last_record_without_nul_is_still_read() {
    let out = format!("100644 blob {A}\ta.txt");
    assert_eq!(parse_ls_tree(out.as_bytes()).unwrap(), vec![entry("100644", A, "a.txt")]);
}

#[test]
fn empty_output_is_no_entries() {
    assert_eq!(parse_ls_tree(b"").unwrap(), Vec::<TreeEntry>::new());
}

#[test]
fn a_non_utf8_path_is_not_utf8_path_with_the_lossy_text() {
    let mut out = format!("100644 blob {A}\tsrc/a").into_bytes();
    out.extend_from_slice(b"\xfe.rs\0");
    assert_eq!(parse_ls_tree(&out), Err(EntriesError::NotUtf8Path("src/a\u{fffd}.rs".into())));
}

#[test]
fn malformed_records_are_bad_output() {
    for out in [
        format!("100644 blob {A} a.txt\0"),
        format!("100644 {A}\ta.txt\0"),
        format!("100644 blob {A} extra\ta.txt\0"),
        format!("100644 blob {A}\t\0"),
    ] {
        assert!(matches!(parse_ls_tree(out.as_bytes()), Err(EntriesError::BadOutput(_))), "{out:?}");
    }
}
