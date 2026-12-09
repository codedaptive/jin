use receipts::{check_folder_name, seal_full_receipt, test_list_name, Dispute, FailingTest, FullReceipt, RunScope, Verdict};
use tempfile::TempDir;

use crate::git_support::{git, write};
use crate::support::receipt;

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
