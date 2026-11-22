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

#[test]
fn package_paths_tells_read_failure_from_unresolved() {
    let manifest = || Ok(b"[package]\nname = \"app\"\n".to_vec());
    let rows = [
        (
            "a: Cargo.toml cannot be read",
            "gone",
            vec![(".", Ok(vec![file("Cargo.toml")]))],
            BTreeMap::from([("Cargo.toml", Err("git failed: bad object".to_owned()))]),
            Err(ProofError::Entries(EntriesError::Git(
                "Cargo.toml could not be read (git failed: bad object): name the paths in covers, or add them with also"
                    .into(),
            ))),
        ),
        (
            "b: the top folder cannot be listed",
            "gone",
            vec![(".", Err("cannot list".to_owned()))],
            BTreeMap::new(),
            Err(ProofError::Entries(EntriesError::Git("cannot list".into()))),
        ),
        (
            "c: no package has the name",
            "gone",
            vec![(".", Ok(vec![file("Cargo.toml")]))],
            BTreeMap::from([("Cargo.toml", manifest())]),
            Err(ProofError::Package(PackageProblem {
                file: "pkg/tensile.toml".into(),
                line: 2,
                col: 6,
                why: "no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also"
                    .into(),
            })),
        ),
        (
            "d: the package at the top resolves",
            "app",
            vec![(".", Ok(vec![file("Cargo.toml"), file("README.md")]))],
            BTreeMap::from([("Cargo.toml", manifest())]),
            Ok(vec![".".to_owned(), "Cargo.toml".to_owned()]),
        ),
    ];
    for (row, package, folders, files, expected) in rows {
        let reader = FakeReader { folders, files };
        assert_eq!(package_paths(&check_naming(package), &reader), expected, "row {row}");
    }
}
