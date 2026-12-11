use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::open_store;
use crate::cover::CoverRules;
use crate::lookup::{ChangeKind, ChangedFiles, FileChange};
use crate::receipt::{CodePart, Receipt};

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(path, digest)| ((*path).to_owned(), (*digest).to_owned())).collect()
}

fn named(pairs: &[(&str, ChangeKind)]) -> ChangedFiles {
    ChangedFiles::Named(
        pairs.iter().map(|(path, change)| FileChange { path: (*path).into(), change: *change }).collect(),
    )
}

#[test]
fn changed_files_since_names_from_the_first_record_it_finds() {
    let id = "0123456789abcdef";
    let commit = Some("0123456789abcdef0123456789abcdef01234567".to_owned());
    let then = [("src/a.rs", "d1"), ("src/b.rs", "d2")];
    let expected = named(&[
        ("src/a.rs", ChangeKind::Modified),
        ("src/b.rs", ChangeKind::Removed),
        ("src/c.rs", ChangeKind::Added),
    ]);
    let rows = [
        ("its own files over a sidecar", map(&then), Some(r#"{"src/x.rs":"d9"}"#), Some(true), expected),
        ("no record, clean not known", map(&[]), None, None, ChangedFiles::NotKnown),
    ];
    let now = map(&[("src/a.rs", "d1x"), ("src/c.rs", "d3")]);
    for (case, files, sidecar, clean, expected) in rows {
        let repo = TempDir::new().unwrap();
        let store = open_store(repo.path()).unwrap();
        if let Some(text) = sidecar {
            fs::write(repo.path().join(format!(".jin/digests/{id}.json")), text).unwrap();
        }
        let receipt = Receipt {
            id: id.into(),
            code: CodePart { files, clean, commit: commit.clone(), ..Default::default() },
            ..Default::default()
        };
        let under = vec!["src".to_owned()];
        assert_eq!(store.changed_files_since(&receipt, Some(&under), &now, &CoverRules::default()), expected, "{case}");
    }
}
