use crate::parse_tree_listing::parse_tree_listing;
use crate::{RevisionEntry, RevisionEntryKind, VcsError};

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const C: &str = "1f7391f92b6a3792204e07e99f71f643cc35e7e1";
const D: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

#[test]
fn parse_tree_listing_reads_records_in_order() {
    use RevisionEntryKind::{ExecutableFile, File, Link, NestedRepository};
    let rows: Vec<(String, Vec<RevisionEntry>)> = vec![
        (
            format!("100644 blob {A}\tsrc/a.rs\0100755 blob {B}\tbin/run\0120000 blob {C}\tlink\0160000 commit {D}\tsub\0"),
            vec![
                RevisionEntry::new(File, A, "src/a.rs"),
                RevisionEntry::new(ExecutableFile, B, "bin/run"),
                RevisionEntry::new(Link, C, "link"),
                RevisionEntry::new(NestedRepository, D, "sub"),
            ],
        ),
        (
            format!("100644 blob {A}\tdocs/my notes.txt\0100644 blob {B}\tsrc/naïve_日本.rs\0"),
            vec![RevisionEntry::new(File, A, "docs/my notes.txt"), RevisionEntry::new(File, B, "src/naïve_日本.rs")],
        ),
        (format!("100644 blob {A}\ta.txt"), vec![RevisionEntry::new(File, A, "a.txt")]),
        (String::new(), vec![]),
    ];
    for (out, expected) in rows {
        assert_eq!(parse_tree_listing(out.as_bytes()), Ok(expected), "{out:?}");
    }
}

#[test]
fn parse_tree_listing_fails_on_bad_records() {
    let mut not_utf8 = format!("100644 blob {A}\tsrc/a").into_bytes();
    not_utf8.extend_from_slice(b"\xfe.rs\0");
    for out in [
        format!("100644 blob {A} a.txt\0").into_bytes(),
        format!("100644 {A}\ta.txt\0").into_bytes(),
        format!("100644 blob {A} extra\ta.txt\0").into_bytes(),
        format!("100644 blob {A}\t\0").into_bytes(),
        format!(" blob {A}\ta.txt\0").into_bytes(),
        format!("040000 tree {A}\tdir\0").into_bytes(),
        format!("100664 blob {A}\ta.txt\0").into_bytes(),
        format!("abc blob {A}\ta.txt\0").into_bytes(),
        not_utf8,
    ] {
        let result = parse_tree_listing(&out);
        assert!(matches!(&result, Err(VcsError::Failed(why)) if why.message.starts_with("ls-tree record")), "{out:?}: {result:?}");
    }
}
