use super::uncommitted_bytes::uncommitted_bytes;
use super::untracked_path::UntrackedPath;

fn file(path: &str, executable: bool, bytes: &[u8]) -> UntrackedPath {
    UntrackedPath::File { path: path.to_owned(), executable, bytes: bytes.to_vec() }
}

/// A row: its name, the diff, the untracked paths and the bytes they must give.
type Row = (&'static str, &'static [u8], Vec<UntrackedPath>, &'static [u8]);

#[test]
fn diff_then_untracked_paths_sorted_and_framed() {
    let link = || UntrackedPath::Link { path: "ln".to_owned(), target: b"t".to_vec() };
    let repo = |content: &[u8]| UntrackedPath::Repository { path: "nested".to_owned(), content: content.to_vec() };
    let rows: Vec<Row> = vec![
        ("empty", b"", vec![], b""),
        ("diff only", b"D\n", vec![], b"D\n"),
        ("file", b"", vec![file("a", false, b"hi")], b"a\0f\0\0\0\0\0\0\0\x02hi"),
        ("executable", b"", vec![file("a", true, b"hi")], b"a\0x\0\0\0\0\0\0\0\x02hi"),
        ("link", b"", vec![link()], b"ln\0l\0\0\0\0\0\0\0\x01t"),
        ("repository, no commit", b"", vec![repo(b"\0")], b"nested\0d\0\0\0\0\0\0\0\x01\0"),
        (
            "repository with content",
            b"",
            vec![repo(b"c1\0a\0f\0\0\0\0\0\0\0\x01z")],
            b"nested\0d\0\0\0\0\0\0\0\x0fc1\0a\0f\0\0\0\0\0\0\0\x01z",
        ),
        (
            "sorted",
            b"",
            vec![file("b", false, b"2"), file("a", false, b"1")],
            b"a\0f\0\0\0\0\0\0\0\x011b\0f\0\0\0\0\0\0\0\x012",
        ),
        ("diff first", b"D\n", vec![file("a", false, b"")], b"D\na\0f\0\0\0\0\0\0\0\0"),
    ];
    for (name, diff, untracked, expected) in rows {
        assert_eq!(uncommitted_bytes(diff, &untracked), expected, "row {name}");
    }
}
