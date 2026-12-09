use std::collections::BTreeSet;
use std::path::PathBuf;

use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::{covered_code_in, FolderRead};

fn file(path: &str, executable: bool, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(executable, bytes.to_vec()) }
}

#[test]
fn covered_code_in_keeps_the_folder_and_hashes_each_cover() {
    let entries = vec![file("README", false, b"r"), file("src/a.rs", false, b"a"), file("srcx/b.rs", false, b"b")];
    let folder = FolderRead {
        entries: entries.clone(),
        tracked: BTreeSet::new(),
        root: PathBuf::new(),
        left_out: BTreeSet::new(),
    };
    let cases = [
        (
            "paths",
            cover_check(Cover::Paths(vec!["src".into()]), None),
            Some(code_hash(&[file("src/a.rs", false, b"a")], &CoverRules::default())),
        ),
        (
            "repository",
            cover_check(Cover::Repository, None),
            Some(code_hash(
                &[file("README", false, b"r"), file("src/a.rs", false, b"a"), file("srcx/b.rs", false, b"b")],
                &CoverRules::default(),
            )),
        ),
        ("missing package", cover_check(Cover::Package(Some("nope".into())), Some("cargo")), None),
    ];
    for (name, check, expected_hash) in cases {
        let result = covered_code_in(&folder, &check);
        match expected_hash {
            Some(hash) => {
                let covered = result.unwrap_or_else(|err| panic!("{name}: {err}"));
                assert_eq!(covered.entries, entries, "{name}");
                assert_eq!(covered.hash, hash, "{name}");
            }
            None => assert!(result.is_err(), "{name}: {result:?}"),
        }
    }
}
