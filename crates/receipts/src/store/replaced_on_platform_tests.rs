use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::receipt::{seal_full_receipt, seal_receipt, FullReceipt, RunScope, SealedReceipt, Verdict};

use super::{open_store, publish_fixture};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-aarch64";

fn put(repo: &std::path::Path, sealed: &SealedReceipt) {
    let folder = repo.join("validation/jin").join(&sealed.receipt.check.id);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
}

#[test]
fn replaced_on_platform_lists_the_checks_directory_receipts_of_the_key_and_platform_oldest_first() {
    let repo = TempDir::new().unwrap();
    let (older, _) = test_receipt("unit", LINUX, 1, Verdict::Proven, &["a"]);
    let (plain, _) = test_receipt("unit", LINUX, 3, Verdict::Failed, &["a"]);
    let newer = seal_full_receipt(FullReceipt {
        receipt: plain.receipt, numbers: vec![], reproduces: None, replaces: vec![older.receipt.id.clone()], settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    })
    .unwrap();
    let (plain, _) = test_receipt("unit", LINUX, 2, Verdict::Proven, &["a"]);
    let mut other_key = plain.receipt;
    other_key.code.before = "e1se".into();
    let other_key = seal_receipt(other_key);
    let (mac, _) = test_receipt("unit", MAC, 1, Verdict::Proven, &["a"]);
    let (lint, _) = test_receipt("lint", LINUX, 1, Verdict::Proven, &["a"]);
    for sealed in [&newer, &older, &other_key, &mac, &lint] {
        put(repo.path(), sealed);
    }
    let mut store = open_store(repo.path()).unwrap();
    let (local, names) = test_receipt("unit", LINUX, 4, Verdict::Failed, &["a"]);
    publish_fixture(&mut store, &local, &names, RunScope::Failed, b"", &json!({})).unwrap();

    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let rows: [(&str, &str, &ReceiptKey, &str, Vec<String>); 4] = [
        ("same key and platform, an already replaced one included, store-only left out", "unit", &key, LINUX,
            vec![older.receipt.id.clone(), newer.receipt.id.clone()]),
        ("another platform", "unit", &key, MAC, vec![mac.receipt.id.clone()]),
        ("another check", "lint", &key, LINUX, vec![lint.receipt.id.clone()]),
        ("a key no receipt has", "unit", &ReceiptKey { code: "none".into(), definition: "ab12".into() }, LINUX,
            vec![]),
    ];
    for (case, check, key, platform, expected) in rows {
        assert_eq!(store.replaced_on_platform(check, key, platform), expected, "{case}");
    }
}

#[test]
fn replaced_on_platform_leaves_out_a_store_only_whole_receipt_in_a_shared_store() {
    let repo = TempDir::new().unwrap();
    let (whole, _) = test_receipt("unit", LINUX, 1, Verdict::Proven, &["a"]);
    let folder = repo.path().join(".jin/receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", whole.receipt.id)), &whole.text).unwrap();
    fs::write(folder.join(format!("{}.scope", whole.receipt.id)), "\"whole\"").unwrap();
    let store = open_store(repo.path()).unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

    assert_eq!(store.replaced_on_platform("unit", &key, LINUX), Vec::<String>::new());
}
