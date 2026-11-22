use std::collections::BTreeMap;

use checks::{EntryKind, FolderEntry, RepoReader};

use super::{package_paths, PackageProblem, ProofError};
use crate::entries::EntriesError;

/// A repository given as folder listings and file reads; a folder not listed here has nothing in it.
struct FakeReader {
    folders: Vec<(&'static str, Result<Vec<FolderEntry>, String>)>,
    files: BTreeMap<&'static str, Result<Vec<u8>, String>>,
}

impl RepoReader for FakeReader {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        self.files.get(path).cloned().unwrap_or_else(|| Err(format!("{path} is not in the fake")))
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        self.folders.iter().find(|(name, _)| *name == folder).map_or(Ok(vec![]), |(_, listing)| listing.clone())
    }
}

fn file(name: &str) -> FolderEntry {
    FolderEntry { name: name.into(), kind: EntryKind::File }
}

fn check_naming(package: &str) -> checks::Check {
    let text = format!("[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = \"package\"\npackage = \"{package}\"\n");
    let files = [checks::CheckFile { path: "pkg/tensile.toml".into(), text }];
    checks::read_checks(&files, &|_| true).checks.remove(0)
}

/// What a row asserts about `package_paths`' answer.
enum Expect {
    /// Exactly this answer.
    Is(Result<Vec<String>, ProofError>),
    /// `ProofError::Entries(EntriesError::Git(text))`, `text` holding each of these.
    GitNaming(&'static [&'static str]),
    /// `ProofError::Package` at `pkg/tensile.toml` line 2 column 6, its why holding this.
    PackageNaming(&'static str),
}

#[test]
fn package_paths_tells_read_failure_from_unresolved() {
    let manifest = || Ok(b"[package]\nname = \"app\"\n".to_vec());
    let rows = [
        (
            "a: Cargo.toml cannot be read",
            "gone",
            vec![(".", Ok(vec![file("Cargo.toml")]))],
            BTreeMap::from([("Cargo.toml", Err("git failed: bad object".to_owned()))]),
            Expect::GitNaming(&["Cargo.toml", "git failed: bad object"]),
        ),
        (
            "b: the top folder cannot be listed",
            "gone",
            vec![(".", Err("cannot list".to_owned()))],
            BTreeMap::new(),
            Expect::Is(Err(ProofError::Entries(EntriesError::Git("cannot list".into())))),
        ),
        (
            "c: no package has the name",
            "gone",
            vec![(".", Ok(vec![file("Cargo.toml")]))],
            BTreeMap::from([("Cargo.toml", manifest())]),
            Expect::PackageNaming("`gone`"),
        ),
        (
            "d: the package at the top resolves",
            "app",
            vec![(".", Ok(vec![file("Cargo.toml"), file("README.md")]))],
            BTreeMap::from([("Cargo.toml", manifest())]),
            Expect::Is(Ok(vec![".".to_owned(), "Cargo.toml".to_owned()])),
        ),
    ];
    for (row, package, folders, files, expected) in rows {
        let reader = FakeReader { folders, files };
        let actual = package_paths(&check_naming(package), &reader);
        match (expected, actual) {
            (Expect::Is(expected), actual) => assert_eq!(actual, expected, "row {row}"),
            (Expect::GitNaming(parts), Err(ProofError::Entries(EntriesError::Git(text)))) => {
                for part in parts {
                    assert!(text.contains(part), "row {row}: {text:?} does not name {part:?}");
                }
            }
            (Expect::PackageNaming(part), Err(ProofError::Package(PackageProblem { file, line, col, why }))) => {
                assert_eq!((file.as_str(), line, col), ("pkg/tensile.toml", 2, 6), "row {row}");
                assert!(why.contains(part), "row {row}: {why:?} does not name {part:?}");
            }
            (_, actual) => panic!("row {row}: {actual:?}"),
        }
    }
}
