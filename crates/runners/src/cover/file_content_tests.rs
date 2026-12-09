use ccvcslib::RevisionEntryKind;
use receipts::EntryContent;

use super::file_content::file_content;

/// A row: its name, the bytes its source gives, the disk's exec bit, the index kind, the object id and the result
/// wanted.
type Row = (
    &'static str,
    &'static [u8],
    Option<bool>,
    Option<RevisionEntryKind>,
    Option<&'static str>,
    Result<EntryContent, String>,
);

const ID: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";

fn file(executable: bool, bytes: &[u8]) -> Result<EntryContent, String> {
    Ok(EntryContent::file(executable, bytes.to_vec()))
}

#[test]
fn file_content_takes_the_disk_first_then_the_index_kind_and_carries_the_id() {
    let rows: [Row; 14] = [
        ("disk exec, index file", b"x", Some(true), Some(RevisionEntryKind::File), None, file(true, b"x")),
        (
            "disk not exec, index exec",
            b"x",
            Some(false),
            Some(RevisionEntryKind::ExecutableFile),
            None,
            file(false, b"x"),
        ),
        (
            "disk not exec, index link stays a file",
            b"a/b",
            Some(false),
            Some(RevisionEntryKind::Link),
            None,
            file(false, b"a/b"),
        ),
        ("disk exec, untracked", b"x", Some(true), None, None, file(true, b"x")),
        ("no disk bit, index exec", b"run", None, Some(RevisionEntryKind::ExecutableFile), None, file(true, b"run")),
        ("no disk bit, index file", b"txt", None, Some(RevisionEntryKind::File), None, file(false, b"txt")),
        (
            "no disk bit, index nested repository",
            b"",
            None,
            Some(RevisionEntryKind::NestedRepository),
            None,
            file(false, b""),
        ),
        ("no disk bit, untracked", b"txt", None, None, None, file(false, b"txt")),
        (
            "no disk bit, index link keeps its text exactly",
            b"..\\a/b",
            None,
            Some(RevisionEntryKind::Link),
            None,
            Ok(EntryContent::Link { target: "..\\a/b".to_owned() }),
        ),
        (
            "no disk bit, index link not UTF-8",
            b"\xff\xfe",
            None,
            Some(RevisionEntryKind::Link),
            None,
            Err("its link target is not UTF-8".to_owned()),
        ),
        (
            "disk exec with an id keys by the id",
            b"x",
            Some(true),
            Some(RevisionEntryKind::File),
            Some(ID),
            Ok(EntryContent::File { executable: true, bytes: Vec::new(), id: Some(ID.to_owned()) }),
        ),
        (
            "no disk bit, index exec with an id",
            b"run",
            None,
            Some(RevisionEntryKind::ExecutableFile),
            Some(ID),
            Ok(EntryContent::File { executable: true, bytes: Vec::new(), id: Some(ID.to_owned()) }),
        ),
        (
            "no disk bit, untracked with an id",
            b"txt",
            None,
            None,
            Some(ID),
            Ok(EntryContent::File { executable: false, bytes: Vec::new(), id: Some(ID.to_owned()) }),
        ),
        (
            "no disk bit, index link ignores the id",
            b"a/b",
            None,
            Some(RevisionEntryKind::Link),
            Some(ID),
            Ok(EntryContent::Link { target: "a/b".to_owned() }),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, bytes, on_disk, kind, id, want)| {
            // A row with an id that is not a link keys by it and never reads the file; a link ignores its id and reads
            // its target.
            let source = || match id {
                Some(_) if kind != Some(RevisionEntryKind::Link) => Err("the bytes were read".to_owned()),
                _ => Ok(bytes.to_vec()),
            };
            let got = file_content(source, on_disk, kind, id.map(str::to_owned));
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
