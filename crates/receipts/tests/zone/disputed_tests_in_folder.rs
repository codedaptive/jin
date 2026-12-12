use receipts::{check_dir, check_folder_name, open_store_mode, seal_full_receipt, seal_receipt, test_list_name, Dispute, FailingTest, FullReceipt, ReceiptsMode, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::git_support::{git, write};
use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn disputed_tests_in_folder_reads_local_receipt_names() {
    let repo = TempDir::new().unwrap();
    let root = repo.path();
    git(root, &["init"]);
    let mut store = open_store_mode(root, ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap();
    let (proven, _, names) = receipt(RunScope::Whole, "linux-x86_64", 1, Verdict::Proven);
    let results = json!([{ "name": "suite::one" }, { "name": "suite::two" }]);
    let (proven, _) = publish_fixture(&mut store, &proven, &names, RunScope::Whole, b"", &results).unwrap();
    let (failed, _, names) = receipt(RunScope::Whole, "linux-x86_64", 2, Verdict::Failed);
    let mut failed = failed.receipt;
    failed.tests.failures = ["suite::one", "suite::two"].iter().map(|name| FailingTest {
        name: (*name).into(), place: "test.rs:1".into(), message: "failed".into(),
    }).collect();
    let (failed, _) = publish_fixture(&mut store, &seal_receipt(failed), &names, RunScope::Whole, b"", &results).unwrap();
    let folders: Vec<_> = std::fs::read_dir(root.join("validation/jin")).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(folders, vec![check_dir(root, "unit")]);
    let files: Vec<_> = std::fs::read_dir(&folders[0]).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(files, vec!["runs.log"]);
    let dispute = Dispute { receipts: vec![proven.receipt, failed.receipt] };
    assert_eq!(store.disputed_tests_in_folder(&dispute), vec!["suite::one", "suite::two"]);
}

type Row = (&'static str, Option<&'static str>, &'static str, &'static [&'static str]);

#[test]
fn disputed_tests_in_folder_reads_lists_and_skipped_names() {
    let rows: [Row; 6] = [
        ("hashed list", Some("hashed"), "none", &["suite::one", "suite::two"]),
        ("legacy list", Some("legacy"), "none", &["suite::one", "suite::two"]),
        ("missing list", None, "none", &[]),
        ("skipped names from the store", Some("hashed"), "store", &["suite::two"]),
        ("skipped names from the directory", Some("hashed"), "directory", &["suite::two"]),
        ("unreadable full receipt", Some("hashed"), "unreadable", &[]),
    ];
    for (name, list_folder, full_location, expected) in rows {
        let repo = TempDir::new().unwrap();
        let root = repo.path();
        git(root, &["init"]);
        let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 1, Verdict::Proven);
        let mut proven = sealed.receipt;
        proven.check.id = "cargo test".into();
        proven.tests.skipped = u64::from(full_location != "none");
        let full = seal_full_receipt(FullReceipt {
            receipt: proven,
            numbers: vec![],
            reproduces: None,
            replaces: vec![],
            settles: vec![],
            skipped_tests: if full_location != "none" { vec!["suite::one".into()] } else { vec![] },
            not_counted: false,
        }).unwrap();
        let proven = full.receipt;
        let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 2, Verdict::Failed);
        let mut failed = sealed.receipt;
        failed.check.id = "cargo test".into();
        failed.tests.failures = ["suite::two", "suite::one", "suite::two", "suite::other"].iter().map(|test| FailingTest {
            name: (*test).into(), place: "test.rs:1".into(), message: "failed".into(),
        }).collect();
        let hashed = format!("validation/jin/{}", check_folder_name("cargo test"));
        if let Some(folder) = list_folder {
            let folder = if folder == "hashed" { &*hashed } else { "validation/jin/cargo test" };
            write(root, &format!("{folder}/{}", test_list_name(&proven.tests.list)), "suite::two\nsuite::one\n");
        }
        match full_location {
            "store" => write(root, &format!(".jin/receipts/{}/{}.json", check_folder_name("cargo test"), proven.id), &full.text),
            "directory" | "unreadable" => write(root, &format!("{hashed}/{}.json", proven.id), &full.text),
            _ => {}
        }
        let store = receipts::open_store(root).unwrap();
        if full_location == "unreadable" {
            assert!(store.receipt(&proven.id).is_some(), "{name}: receipt not indexed");
            write(root, &format!("{hashed}/{}.json", proven.id), "not JSON");
        }
        let dispute = Dispute { receipts: vec![proven, failed] };
        assert_eq!(store.disputed_tests_in_folder(&dispute), expected, "{name}");
    }
}
