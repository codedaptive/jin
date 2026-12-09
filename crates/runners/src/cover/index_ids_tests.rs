use std::collections::BTreeMap;
use std::path::PathBuf;

use ccvcslib::{IndexEntry, Revision, RevisionEntryKind};

use super::index_ids::index_ids;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8f29ae775ad8c2e48c5391";
const C: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

/// A row: its name, the index entries, and the map wanted, or a word the error must hold (a bad path's name).
type Row = (&'static str, Vec<IndexEntry>, Result<Vec<(&'static str, &'static str)>, &'static str>);

fn entry(path: impl Into<PathBuf>, kind: RevisionEntryKind, id: &str, stage: u8) -> IndexEntry {
    IndexEntry { path: path.into(), kind, id: Revision(id.to_owned()), stage }
}

fn rows() -> Vec<Row> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<Row> = vec![
        ("no entries", Vec::new(), Ok(Vec::new())),
        ("a merged path", vec![entry("plain.txt", RevisionEntryKind::File, A, 0)], Ok(vec![("plain.txt", A)])),
        (
            "two merged paths, a link among them",
            vec![
                entry("run.sh", RevisionEntryKind::ExecutableFile, A, 0),
                entry("sub/link", RevisionEntryKind::Link, B, 0),
            ],
            Ok(vec![("run.sh", A), ("sub/link", B)]),
        ),
        (
            "an unmerged path listed out of order keeps stage 1",
            vec![
                entry("both.txt", RevisionEntryKind::File, C, 3),
                entry("both.txt", RevisionEntryKind::File, A, 1),
                entry("both.txt", RevisionEntryKind::File, B, 2),
            ],
            Ok(vec![("both.txt", A)]),
        ),
        (
            "a gitlink is skipped",
            vec![
                entry("vendor/lib", RevisionEntryKind::NestedRepository, C, 0),
                entry("a.txt", RevisionEntryKind::File, B, 0),
            ],
            Ok(vec![("a.txt", B)]),
        ),
    ];
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        rows.push((
            "a path that is not UTF-8",
            vec![entry(OsStr::from_bytes(b"bad\xff"), RevisionEntryKind::File, A, 0)],
            Err("bad"),
        ));
    }
    rows
}

#[test]
fn index_ids_maps_each_path_to_its_lowest_stage_id() {
    let failures: Vec<String> = rows()
        .into_iter()
        .filter_map(|(name, entries, want)| {
            let got = index_ids(&entries);
            let fine = match (&got, &want) {
                (Ok(map), Ok(pairs)) => {
                    let wanted: BTreeMap<String, String> =
                        pairs.iter().map(|(path, id)| ((*path).to_owned(), (*id).to_owned())).collect();
                    *map == wanted
                }
                (Err(message), Err(word)) => message.contains(word),
                _ => false,
            };
            (!fine).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
