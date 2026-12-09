use std::collections::BTreeSet;
use std::path::PathBuf;

use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::{covered_code_in, covered_hash_in, FolderRead};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

#[test]
fn covered_hash_in_matches_each_cover() {
    let folder = FolderRead {
        entries: vec![file("README", b"r"), file("src/a.rs", b"a"), file("srcx/b.rs", b"b")],
        tracked: BTreeSet::new(),
        root: PathBuf::new(),
        left_out: BTreeSet::new(),
    };
    let cases = [
        (
            "paths",
            cover_check(Cover::Paths(vec!["src".into()]), None),
            Some(code_hash(&[file("src/a.rs", b"a")], &CoverRules::default())),
        ),
        (
            "repository",
            cover_check(Cover::Repository, None),
            Some(code_hash(
                &[file("README", b"r"), file("src/a.rs", b"a"), file("srcx/b.rs", b"b")],
                &CoverRules::default(),
            )),
        ),
        ("missing package", cover_check(Cover::Package(Some("nope".into())), Some("cargo")), None),
    ];
    for (name, check, expected_hash) in cases {
        let result = covered_hash_in(&folder, &check);
        let shared = covered_code_in(&folder, &check).map(|covered| covered.hash);
        assert_eq!(result, shared, "{name}");
        match expected_hash {
            Some(hash) => assert_eq!(result, Ok(hash), "{name}"),
            None => assert!(result.is_err(), "{name}: {result:?}"),
        }
    }
}
