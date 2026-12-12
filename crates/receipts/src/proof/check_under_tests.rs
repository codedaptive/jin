use checks::{CheckFile, Cover, EntryKind, FolderEntry, RepoReader};

use crate::check_under;

struct AppRepo;

impl RepoReader for AppRepo {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        match path {
            "pkg/Cargo.toml" => Ok(b"[package]\nname = \"app\"\n".to_vec()),
            _ => Err(path.into()),
        }
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        Ok(match folder {
            "." => vec![FolderEntry { name: "pkg".into(), kind: EntryKind::Folder }],
            "pkg" => vec![FolderEntry { name: "Cargo.toml".into(), kind: EntryKind::File }],
            _ => vec![],
        })
    }
}

#[test]
fn check_under_resolves_covers_and_adds_pins() {
    let files = [CheckFile { path: "jin.toml".into(), text: "[[check]]\nid = \"app\"\nrun = \"cargo test\"\n".into() }];
    let mut check = checks::read_checks(&files, &|_| true).checks.remove(0);
    for (cover, pins, expected) in [
        (Cover::Repository, vec![], None),
        (Cover::Paths(vec!["src".into()]), vec!["pin".into()], Some(vec!["pin".into(), "src".into()])),
        (Cover::Package(Some("app".into())), vec![], Some(vec!["pkg".into()])),
    ] {
        check.cover = cover;
        assert_eq!(check_under(&AppRepo, &check, &pins), Ok(expected), "{:?}", check.cover);
    }
}
