use ccvcslib::RevisionEntryKind;
use receipts::EntryContent;

use super::file_content::file_content;

/// A row: its name, the bytes, the disk's exec bit, the index kind and the result wanted.
type Row = (&'static str, &'static [u8], Option<bool>, Option<RevisionEntryKind>, Result<EntryContent, String>);

fn file(executable: bool, bytes: &[u8]) -> Result<EntryContent, String> {
    Ok(EntryContent::File { executable, bytes: bytes.to_vec() })
}

#[test]
fn file_content_takes_the_disk_first_then_the_index_kind() {
    let rows: [Row; 10] = [
        ("disk exec, index file", b"x", Some(true), Some(RevisionEntryKind::File), file(true, b"x")),
        ("disk not exec, index exec", b"x", Some(false), Some(RevisionEntryKind::ExecutableFile), file(false, b"x")),
        ("disk not exec, index link stays a file", b"a/b", Some(false), Some(RevisionEntryKind::Link), file(false, b"a/b")),
        ("disk exec, untracked", b"x", Some(true), None, file(true, b"x")),
        ("no disk bit, index exec", b"run", None, Some(RevisionEntryKind::ExecutableFile), file(true, b"run")),
        ("no disk bit, index file", b"txt", None, Some(RevisionEntryKind::File), file(false, b"txt")),
        ("no disk bit, index nested repository", b"", None, Some(RevisionEntryKind::NestedRepository), file(false, b"")),
        ("no disk bit, untracked", b"txt", None, None, file(false, b"txt")),
        (
            "no disk bit, index link keeps its text exactly",
            b"..\\a/b",
            None,
            Some(RevisionEntryKind::Link),
            Ok(EntryContent::Link { target: "..\\a/b".to_owned() }),
        ),
        (
            "no disk bit, index link not UTF-8",
            b"\xff\xfe",
            None,
            Some(RevisionEntryKind::Link),
            Err("its link target is not UTF-8".to_owned()),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, bytes, on_disk, kind, want)| {
            let got = file_content(bytes.to_vec(), on_disk, kind);
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
