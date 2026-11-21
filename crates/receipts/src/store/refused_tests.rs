use std::fs;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::Verdict;

use super::open_store;

#[test]
fn each_file_that_is_not_a_receipt_is_named_from_the_top() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/tensile/unit");
    fs::create_dir_all(&folder).unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    fs::write(folder.join("bad.json"), "nope").unwrap();
    fs::write(folder.join("notes.md"), "not read").unwrap();
    let refused = open_store(repo.path()).unwrap().refused();
    assert_eq!(refused, vec!["validation/tensile/unit/bad.json: not JSON".to_owned()]);
}

#[test]
fn a_clean_directory_refuses_nothing() {
    let repo = TempDir::new().unwrap();
    assert!(open_store(repo.path()).unwrap().refused().is_empty());
}
