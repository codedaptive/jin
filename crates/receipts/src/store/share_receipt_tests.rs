use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_receipt, Reach, SealedReceipt, Verdict};

use super::share_receipt;

fn folder(repo: &TempDir) -> std::path::PathBuf {
    repo.path().join("validation/jin/unit")
}

fn share(repo: &TempDir, sealed: &SealedReceipt, names: &[String]) -> Vec<String> {
    share_receipt(repo.path(), &repo.path().join(".jin/tmp"), sealed, names).unwrap()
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

#[test]
fn rotation_keeps_every_named_list_and_removes_unnamed_lists() {
    enum Reference { Earlier, Base, BaseEarlier, None }
    struct Case {
        name: &'static str,
        hash: &'static str,
        reference: Reference,
        kept: bool,
        check: &'static str,
        legacy: bool,
    }
    let cases = [
        Case { name: "earlier_list", hash: "e4a1", reference: Reference::Earlier, kept: true, check: "unit", legacy: false },
        Case { name: "base_list", hash: "ba51", reference: Reference::Base, kept: true, check: "unit", legacy: false },
        Case { name: "base_earlier_list", hash: "ba52", reference: Reference::BaseEarlier, kept: true, check: "unit", legacy: false },
        Case { name: "unnamed", hash: "0ddba11", reference: Reference::None, kept: false, check: "unit", legacy: false },
        Case { name: "earlier_list_in_legacy_folder", hash: "e4a2", reference: Reference::Earlier, kept: true, check: "Unit", legacy: true },
    ];
    let mut failures = Vec::new();
    for case in cases {
        let repo = TempDir::new().unwrap();
        let (old, old_names) = test_receipt(case.check, "linux-x86_64", 1, Verdict::Proven, &["t::old"]);
        share(&repo, &old, &old_names);
        let list_dir = if case.legacy { repo.path().join("validation/jin").join(case.check) } else { folder(&repo) };
        let list = list_dir.join(format!("tests-{}.txt", case.hash));
        if case.legacy {
            fs::create_dir_all(&list_dir).unwrap();
            fs::write(&list, "t::saved\n").unwrap();
        }
        let (mac, names) = test_receipt(case.check, "macos-arm64", 2, Verdict::Proven, &["t::mac"]);
        let mut mac = mac.receipt.clone();
        match case.reference {
            Reference::Earlier => mac.tests.earlier_list = Some(case.hash.into()),
            Reference::Base | Reference::BaseEarlier => {
                let (base, _) = test_receipt(case.check, "macos-arm64", 0, Verdict::Proven, &["t::base"]);
                let mut base = base.receipt.clone();
                if matches!(case.reference, Reference::Base) {
                    base.tests.list = case.hash.into();
                } else {
                    base.tests.earlier_list = Some(case.hash.into());
                }
                mac.reach = Some(Reach {
                    base: "base-commit".into(),
                    tests: vec!["t::mac".into()],
                    base_receipt: serde_json::from_str(&seal_receipt(base).text).unwrap(),
                });
            }
            Reference::None => {}
        }
        share(&repo, &seal_receipt(mac), &names);
        if case.legacy && !list.exists() {
            failures.push(format!("{}: list removed when sharing mac receipt", case.name));
        }
        fs::write(&list, "t::saved\n").unwrap();
        let (new, new_names) = test_receipt(case.check, "linux-x86_64", 3, Verdict::Proven, &["t::new"]);
        share(&repo, &new, &new_names);
        let actual = list.exists();
        if actual != case.kept {
            failures.push(format!("{}: expected kept={}, actual kept={actual}", case.name, case.kept));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
