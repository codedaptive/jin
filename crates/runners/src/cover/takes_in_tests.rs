use std::collections::BTreeSet;
use std::path::PathBuf;

use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::{covered_hash_in, takes_in, FolderRead};

fn file(path: &str) -> CoverEntry {
    let bytes = match path {
        "Cargo.toml" => b"[package]\nname = \"root\"\n".as_slice(),
        "app/Cargo.toml" => b"[package]\nname = \"app\"\n".as_slice(),
        _ => path.as_bytes(),
    };
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

#[test]
fn takes_in_agrees_with_covered_hash_in() {
    let folder = FolderRead {
        entries: [
            ".jin/x",
            "Cargo.lock",
            "Cargo.toml",
            "README.md",
            "app/Cargo.toml",
            "app/cache/drop.txt",
            "app/cache/recover.txt",
            "app/cache/tree/item.txt",
            "app/src/lib.rs",
            "other/start.sh",
            "other/x.rs",
            "sub/jin.toml",
            "validation/jin/x",
        ]
        .into_iter()
        .map(file)
        .collect(),
        tracked: BTreeSet::new(),
        root: PathBuf::new(),
        left_out: BTreeSet::new(),
    };
    let cases = [
        (
            "repository",
            Cover::Repository,
            vec![],
            vec![
                "Cargo.lock", "Cargo.toml", "README.md", "app/Cargo.toml", "app/cache/recover.txt",
                "app/cache/tree/item.txt", "app/src/lib.rs", "other/start.sh", "other/x.rs",
            ],
        ),
        (
            "paths",
            Cover::Paths(vec!["app".into()]),
            vec![],
            vec![
                "Cargo.lock", "app/Cargo.toml", "app/cache/recover.txt", "app/cache/tree/item.txt",
                "app/src/lib.rs", "other/start.sh",
            ],
        ),
        (
            "named package",
            Cover::Package(Some("app".into())),
            vec!["Cargo.lock", "Cargo.toml", "app"],
            vec![
                "Cargo.lock", "Cargo.toml", "app/Cargo.toml", "app/cache/recover.txt",
                "app/cache/tree/item.txt", "app/src/lib.rs", "other/start.sh",
            ],
        ),
        (
            "implicit root package",
            Cover::Package(None),
            vec![".", "Cargo.lock", "Cargo.toml"],
            vec![
                "Cargo.lock", "Cargo.toml", "README.md", "app/Cargo.toml", "app/cache/recover.txt",
                "app/cache/tree/item.txt", "app/src/lib.rs", "other/start.sh", "other/x.rs",
            ],
        ),
    ];
    let failures: Vec<String> = cases
        .into_iter()
        .filter_map(|(name, cover, package, expected)| {
            let mut check = cover_check(cover, Some("cargo"));
            check.starts = Some("other/start.sh".into());
            check.ignore = vec!["app/cache/".into()];
            check.also = vec!["app/cache/recover.txt".into(), "app/cache/tree/".into()];
            let package: Vec<String> = package.into_iter().map(str::to_owned).collect();
            let taken: Vec<&str> = folder.entries.iter()
                .filter(|entry| takes_in(&entry.path, &check, &package))
                .map(|entry| entry.path.as_str())
                .collect();
            let hash = covered_hash_in(&folder, &check);
            let expected_hash = code_hash(&expected.iter().map(|path| file(path)).collect::<Vec<_>>(), &CoverRules::default());
            (taken != expected || hash != Ok(expected_hash.clone())).then(|| {
                format!("{name}: taken {taken:?}, expected {expected:?}, hash {hash:?}, expected {expected_hash}")
            })
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
