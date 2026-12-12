use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::open_store;
use crate::cover::CoverRules;
use crate::receipt::Receipt;
use crate::test_repo::{git, repo_with};

#[test]
fn covered_files_returns_none_when_the_commit_covers_no_files() {
    let repo = TempDir::new().unwrap();
    repo_with(repo.path(), &[("src/a.rs", "fn a() {}\n")]);
    let store = open_store(repo.path()).unwrap();
    let mut receipt = Receipt { id: "0123456789abcdef".into(), ..Default::default() };
    receipt.code.clean = Some(true);
    receipt.code.commit = Some(git(repo.path(), &["rev-parse", "HEAD"]));
    receipt.code.before = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into();
    assert_eq!(store.covered_files(&receipt, Some(&["docs".to_owned()]), &CoverRules::default()), None);
}

#[test]
fn covered_files_returns_the_first_nonempty_record() {
    let id = "0123456789abcdef";
    let kept = Some(BTreeMap::from([("src/x.rs".into(), "d9".into())]));
    let own = Some(BTreeMap::from([("src/a.rs".into(), "d1".into())]));
    let rows = [
        ("kept over own", Some(r#"{"src/x.rs":"d9"}"#), true, kept),
        ("own alone", None, true, own.clone()),
        ("empty sidecar", Some("{}"), true, own),
        ("no record, clean not known", None, false, None),
    ];
    for (case, sidecar, has_files, expected) in rows {
        let repo = TempDir::new().unwrap();
        let store = open_store(repo.path()).unwrap();
        if let Some(text) = sidecar {
            fs::write(repo.path().join(format!(".jin/digests/{id}.json")), text).unwrap();
        }
        let mut receipt = Receipt { id: id.into(), ..Default::default() };
        if has_files {
            receipt.code.files.insert("src/a.rs".into(), "d1".into());
        }
        assert_eq!(store.covered_files(&receipt, None, &CoverRules::default()), expected, "{case}");
    }
}
