use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{SealedReceipt, Verdict};

use super::share_receipt;

fn folder(repo: &TempDir) -> std::path::PathBuf {
    repo.path().join("validation/tensile/unit")
}

fn share(repo: &TempDir, sealed: &SealedReceipt, names: &[String]) -> Vec<String> {
    share_receipt(repo.path(), &repo.path().join(".tensile/tmp"), sealed, names, &|_| true).unwrap()
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn the_receipt_and_its_list_are_written() {
    let repo = TempDir::new().unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::b", "t::a"]);
    assert!(share(&repo, &sealed, &names).is_empty());
    let id = &sealed.receipt.id;
    assert_eq!(fs::read_to_string(folder(&repo).join(format!("{id}.json"))).unwrap(), sealed.text);
    let list = format!("tests-{}.txt", sealed.receipt.tests.list);
    assert_eq!(fs::read_to_string(folder(&repo).join(list)).unwrap(), "t::a\nt::b\n");
}

#[test]
fn a_list_already_there_is_not_rewritten() {
    let repo = TempDir::new().unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let list = folder(&repo).join(format!("tests-{}.txt", sealed.receipt.tests.list));
    fs::create_dir_all(folder(&repo)).unwrap();
    fs::write(&list, "as it was\n").unwrap();
    share(&repo, &sealed, &names);
    assert_eq!(fs::read_to_string(&list).unwrap(), "as it was\n");
}

#[test]
fn the_same_platforms_earlier_receipt_and_its_list_go_and_nothing_else() {
    let repo = TempDir::new().unwrap();
    let (old, old_names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::old"]);
    let (mac, mac_names) = test_receipt("unit", "macos-arm64", 2, Verdict::Proven, &["t::mac"]);
    share(&repo, &old, &old_names);
    share(&repo, &mac, &mac_names);
    fs::write(folder(&repo).join("bad.json"), "not a receipt").unwrap();
    fs::write(folder(&repo).join("notes.md"), "someone's notes").unwrap();
    let (new, new_names) = test_receipt("unit", "linux-x86_64", 3, Verdict::Failed, &["t::new"]);

    assert_eq!(share(&repo, &new, &new_names), vec![old.receipt.id.clone()]);
    let mut expected = vec![
        format!("{}.json", new.receipt.id),
        format!("{}.json", mac.receipt.id),
        format!("tests-{}.txt", new.receipt.tests.list),
        format!("tests-{}.txt", mac.receipt.tests.list),
        "bad.json".to_owned(),
        "notes.md".to_owned(),
    ];
    expected.sort();
    assert_eq!(names_in(&folder(&repo)), expected);
}

#[test]
fn a_list_another_remaining_receipt_names_is_kept() {
    let repo = TempDir::new().unwrap();
    let (old, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let (mac, _) = test_receipt("unit", "macos-arm64", 2, Verdict::Proven, &["t::a"]);
    share(&repo, &old, &names);
    share(&repo, &mac, &names);
    let (new, new_names) = test_receipt("unit", "linux-x86_64", 3, Verdict::Proven, &["t::b"]);
    share(&repo, &new, &new_names);
    assert!(folder(&repo).join(format!("tests-{}.txt", old.receipt.tests.list)).exists());
}
