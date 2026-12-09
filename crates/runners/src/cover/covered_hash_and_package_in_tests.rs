use std::collections::BTreeSet;
use std::path::PathBuf;

use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::{covered_code_and_package_in, covered_hash_and_package_in, covered_hash_in, FolderRead};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

#[test]
fn covered_hash_and_package_in_matches_each_cover() {
    let folder = FolderRead {
        entries: vec![
            file("README.md", b"r"),
            file("app/Cargo.toml", b"[package]\nname = \"app\"\n"),
            file("app/src/lib.rs", b"a"),
            file("other/x.rs", b"o"),
        ],
        tracked: BTreeSet::new(),
        root: PathBuf::new(),
        left_out: BTreeSet::new(),
    };
    let cases = [
        (
            "repository",
            cover_check(Cover::Repository, None),
            Some((
                code_hash(
                    &[
                        file("README.md", b"r"),
                        file("app/Cargo.toml", b"[package]\nname = \"app\"\n"),
                        file("app/src/lib.rs", b"a"),
                        file("other/x.rs", b"o"),
                    ],
                    &CoverRules::default(),
                ),
                vec![],
            )),
        ),
        (
            "paths",
            cover_check(Cover::Paths(vec!["app/src".into()]), None),
            Some((code_hash(&[file("app/src/lib.rs", b"a")], &CoverRules::default()), vec![])),
        ),
        (
            "named package",
            cover_check(Cover::Package(Some("app".into())), Some("cargo")),
            Some((
                code_hash(
                    &[file("app/Cargo.toml", b"[package]\nname = \"app\"\n"), file("app/src/lib.rs", b"a")],
                    &CoverRules::default(),
                ),
                vec!["app".into()],
            )),
        ),
        ("missing package", cover_check(Cover::Package(Some("nope".into())), Some("cargo")), None),
    ];
    let failures: Vec<String> = cases
        .into_iter()
        .filter_map(|(name, check, expected)| {
            let got = covered_hash_and_package_in(&folder, &check);
            let hash = covered_hash_in(&folder, &check);
            let paths = covered_code_and_package_in(&folder, &check).map(|(_, paths)| paths);
            let matches = match &expected {
                Some((expected_hash, expected_paths)) => {
                    got == Ok((expected_hash.clone(), expected_paths.clone()))
                        && hash == Ok(expected_hash.clone())
                        && paths == Ok(expected_paths.clone())
                }
                None => {
                    got.is_err()
                        && hash.is_err()
                        && paths.is_err()
                        && got.as_ref().err() == hash.as_ref().err()
                        && got.as_ref().err() == paths.as_ref().err()
                }
            };
            (!matches).then(|| format!("{name}: got {got:?}, hash {hash:?}, paths {paths:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
