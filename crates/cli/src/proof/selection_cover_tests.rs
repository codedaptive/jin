use std::collections::BTreeMap;

use checks::{Check, Cover, EntryKind, FolderEntry, Kind, RepoReader};

use super::selection_cover;

/// A repository of fixed files, path to bytes; every listed entry is a file or a folder above one.
struct MapReader(BTreeMap<String, Vec<u8>>);

impl RepoReader for MapReader {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        self.0.get(path).cloned().ok_or_else(|| format!("{path} is not in the repository"))
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        runners::folder_listing(self.0.keys().map(|path| (path.as_str(), ())), folder, &|()| Ok(EntryKind::File))
    }
}

fn reader(files: &[(&str, &str)]) -> MapReader {
    MapReader(files.iter().map(|(path, text)| (path.to_string(), text.as_bytes().to_vec())).collect())
}

fn check(cover: Cover, runner: Option<&str>) -> Check {
    Check {
        runner: runner.map(str::to_owned),
        also: vec!["docs/x.txt".into()],
        ..Check::new("app".into(), "crates/app/jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, cover)
    }
}

/// A row: its name, the check, the repository's files and the cover set expected, `Err` when it cannot be resolved.
type Row<'a> = (&'a str, Check, &'a [(&'a str, &'a str)], Result<Option<&'a [&'a str]>, ()>);

#[test]
fn selection_cover_is_the_hashed_set() {
    let package = [
        ("Cargo.lock", "lock"),
        ("README.md", "readme"),
        ("crates/app/Cargo.toml", "[package]\nname = \"app\"\n"),
        ("crates/app/jin.toml", ""),
        ("crates/app/src/lib.rs", ""),
    ];
    let mut with_starts = check(Cover::Paths(vec!["src".into(), "lib".into(), "src".into()]), None);
    with_starts.starts = Some("tools/run.sh".into());
    let rows: [Row; 5] = [
        ("paths with also and starts", with_starts, &[], Ok(Some(&["docs/x.txt", "lib", "src", "tools/run.sh"]))),
        ("the whole repository", check(Cover::Repository, None), &[], Ok(None)),
        ("an item `.`", check(Cover::Paths(vec![".".into()]), None), &[], Ok(None)),
        (
            "a resolved package with cargo's pinning files",
            check(Cover::Package(None), Some("cargo")),
            &package,
            Ok(Some(&["Cargo.lock", "crates/app", "docs/x.txt", "rust-toolchain", "rust-toolchain.toml"])),
        ),
        (
            "a package with no manifest",
            check(Cover::Package(None), Some("cargo")),
            &[("crates/app/jin.toml", ""), ("crates/app/src/lib.rs", "")],
            Err(()),
        ),
    ];
    for (name, check, files, expected) in rows {
        let expected: Result<Option<Vec<String>>, ()> =
            expected.map(|set| set.map(|paths| paths.iter().map(|p| p.to_string()).collect()));
        assert_eq!(selection_cover(&check, &reader(files)).map_err(|_| ()), expected, "{name}");
    }
}
