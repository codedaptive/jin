use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_receipt, seal_receipt_built, Reach, SealedReceipt, Verdict};

use super::share_receipt;

fn folder(repo: &TempDir) -> std::path::PathBuf {
    repo.path().join("validation/jin/unit")
}

fn share(repo: &TempDir, sealed: &SealedReceipt, names: &[String]) -> Vec<String> {
    share_receipt(repo.path(), &repo.path().join(".jin/tmp"), sealed, names, false).unwrap()
}

/// A proven receipt of check `unit` with covered code `code` (its key's code), validly signed when `signed`.
fn keyed(platform: &str, started_ms: u64, code: &str, signed: bool, name: &str) -> (SealedReceipt, Vec<String>) {
    let (sealed, names) = test_receipt("unit", platform, started_ms, Verdict::Proven, &[name]);
    let mut receipt = sealed.receipt;
    receipt.code.before = code.into();
    receipt.code.after = code.into();
    (if signed { seal_receipt_built(receipt, "build-one") } else { seal_receipt(receipt) }, names)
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
fn removes_other_key_and_older_unsigned_receipts_of_its_platform_and_nothing_else() {
    // Each row: case, the other receipt's platform, start, code and whether it is signed, whether the new receipt
    // (linux, started 3, code c0de) is signed, `newer_stay`, whether the other receipt is removed.
    let rows = [
        ("same key, validly signed, older", "linux-x86_64", 1, "c0de", true, true, false, false),
        ("same key, unsigned, older, new unsigned", "linux-x86_64", 1, "c0de", false, false, false, false),
        ("same key, unsigned, older, new signed", "linux-x86_64", 1, "c0de", false, true, true, true),
        ("same key, unsigned, newer, new signed", "linux-x86_64", 5, "c0de", false, true, true, false),
        ("other key, older", "linux-x86_64", 1, "d1ff", false, false, true, true),
        ("other key, newer, newer_stay", "linux-x86_64", 5, "d1ff", false, false, true, false),
        ("other key, newer, not newer_stay", "linux-x86_64", 5, "d1ff", false, false, false, true),
        ("other platform, other key, older", "macos-arm64", 1, "d1ff", false, true, false, false),
    ];
    let mut failures = Vec::new();
    for (case, platform, started, code, signed, new_signed, newer_stay, removed) in rows {
        let repo = TempDir::new().unwrap();
        let (other, other_names) = keyed(platform, started, code, signed, "t::old");
        share(&repo, &other, &other_names);
        fs::write(folder(&repo).join("bad.json"), "not a receipt").unwrap();
        fs::write(folder(&repo).join("notes.md"), "someone's notes").unwrap();
        let (new, new_names) = keyed("linux-x86_64", 3, "c0de", new_signed, "t::new");

        let got = share_receipt(repo.path(), &repo.path().join(".jin/tmp"), &new, &new_names, newer_stay).unwrap();

        let expected_removed = if removed { vec![other.receipt.id.clone()] } else { Vec::new() };
        if got != expected_removed {
            failures.push(format!("{case}: removed {got:?}"));
        }
        let mut expected = vec![
            format!("{}.json", new.receipt.id),
            format!("tests-{}.txt", new.receipt.tests.list),
            "bad.json".to_owned(),
            "notes.md".to_owned(),
        ];
        if !removed {
            expected.push(format!("{}.json", other.receipt.id));
            expected.push(format!("tests-{}.txt", other.receipt.tests.list));
        }
        expected.sort();
        if names_in(&folder(&repo)) != expected {
            failures.push(format!("{case}: folder holds {:?}", names_in(&folder(&repo))));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_list_another_remaining_receipt_names_is_kept() {
    let repo = TempDir::new().unwrap();
    let (old, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let (mac, _) = test_receipt("unit", "macos-arm64", 2, Verdict::Proven, &["t::a"]);
    share(&repo, &old, &names);
    share(&repo, &mac, &names);
    let (new, new_names) = keyed("linux-x86_64", 3, "d1ff", false, "t::b");
    assert_eq!(share(&repo, &new, &new_names), vec![old.receipt.id.clone()]);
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
                    completeness: Vec::new(),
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
