use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_full_receipt, FullReceipt, ReceiptFileError, RunScope, SealedReceipt, Verdict};

use super::{rebuild_index, test_reach_receipt, RefusedCopy, StoreIndex};

fn put(folder: &Path, sealed: &SealedReceipt, scope: Option<&str>) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    if let Some(scope) = scope {
        fs::write(folder.join(format!("{}.scope", sealed.receipt.id)), scope).unwrap();
    }
}

/// Receipt `n` of check `unit` from `test_receipt`, sealed again naming `replaces`.
fn naming(n: u64, replaces: &[&str]) -> SealedReceipt {
    let (plain, _) = test_receipt("unit", "linux-x86_64", n, Verdict::Proven, &["a"]);
    let replaces = replaces.iter().map(|id| (*id).to_owned()).collect();
    seal_full_receipt(FullReceipt {
        receipt: plain.receipt, numbers: vec![], reproduces: None, replaces, settles: vec![], skipped_tests: vec![], not_counted: false,
    })
    .unwrap()
}

#[test]
fn directory_and_store_receipts_are_both_known_once_each() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let shared = naming(1, &["0000000000000001"]);
    let local = naming(2, &["0000000000000002"]);
    put(&repo.path().join("validation/jin/unit"), &shared, None);
    put(&base.join("receipts/unit"), &shared, Some("\"whole\""));
    put(&base.join("receipts/unit"), &local, Some("\"failed\""));

    let index = rebuild_index(repo.path(), &base, "fp".into());
    assert_eq!(index.fingerprint, "fp");
    assert_eq!(index.version, StoreIndex::VERSION);
    let seen: Vec<_> =
        index.receipts.iter().map(|stored| (stored.receipt.id.clone(), stored.scope, stored.in_directory)).collect();
    assert_eq!(
        seen,
        vec![(shared.receipt.id.clone(), RunScope::Whole, true), (local.receipt.id.clone(), RunScope::Failed, false)]
    );
    assert_eq!(index.replaces, BTreeMap::from([(shared.receipt.id.clone(), vec!["0000000000000001".to_owned()])]));
}

#[test]
fn a_directory_file_that_is_not_a_receipt_gets_a_refused_line() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("bad.json"), "nope").unwrap();
    let index = rebuild_index(repo.path(), &repo.path().join(".jin"), "fp".into());
    assert!(index.receipts.is_empty());
    assert_eq!(index.refused, vec!["validation/jin/unit/bad.json: not JSON".to_owned()]);
}

#[test]
fn a_reach_receipt_in_the_directory_is_indexed_as_reach() {
    let repo = TempDir::new().unwrap();
    let (plain, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let reach = test_reach_receipt(&plain, "b45e");
    put(&repo.path().join("validation/jin/unit"), &reach, None);

    let index = rebuild_index(repo.path(), &repo.path().join(".jin"), "fp".into());
    let seen: Vec<_> =
        index.receipts.iter().map(|stored| (stored.receipt.id.clone(), stored.scope, stored.in_directory)).collect();
    assert_eq!(seen, vec![(reach.receipt.id.clone(), RunScope::Reach, true)]);
}

#[test]
fn a_store_copy_that_is_not_a_receipt_is_kept_whether_or_not_the_directory_has_its_twin() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let (shared, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    put(&repo.path().join("validation/jin/unit"), &shared, None);
    let folder = base.join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    let twin = folder.join(format!("{}.json", shared.receipt.id));
    let alone = folder.join("0000000000000000.json");
    fs::write(&twin, "{ torn").unwrap();
    fs::write(&alone, "nope").unwrap();

    let index = rebuild_index(repo.path(), &base, "fp".into());
    let seen: Vec<_> = index.receipts.iter().map(|stored| (stored.receipt.id.clone(), stored.in_directory)).collect();
    assert_eq!(seen, vec![(shared.receipt.id.clone(), true)]);
    assert!(index.refused.is_empty());
    let mut expected = vec![
        RefusedCopy {
            check_folder: "unit".into(),
            id: shared.receipt.id.clone(),
            error: ReceiptFileError::NotJson { path: twin },
        },
        RefusedCopy {
            check_folder: "unit".into(),
            id: "0000000000000000".into(),
            error: ReceiptFileError::NotJson { path: alone },
        },
    ];
    expected.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(index.refused_copies, expected);
}
