use std::{fs, time::Duration};

use receipts::{
    answer_on_platform, current_platform, key_of, open_store, seal_full_receipt_built, seal_receipt_built,
    CheckRules, FullReceipt, Narrowing, RunScope, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn publish_keeps_same_key_then_removes_it_on_new_key() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let platform = current_platform();
    let (plain, _, names) = receipt(RunScope::Whole, &platform, 1, Verdict::Proven);
    let old = seal_receipt_built(plain.receipt, "build-one");
    let (old, _) = publish_fixture(&mut store, &old, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (plain, _, _) = receipt(RunScope::Whole, &platform, 2, Verdict::Failed);
    let side = seal_full_receipt_built(FullReceipt {
        receipt: plain.receipt, replaces: vec![old.receipt.id.clone()], ..Default::default()
    }, "build-one").unwrap();
    let (side, _) = publish_fixture(&mut store, &side, &names, RunScope::Whole, b"", &json!({})).unwrap();

    let folder = repo.path().join("validation/jin/unit");
    let old_file = folder.join(format!("{}.json", old.receipt.id));
    let side_file = folder.join(format!("{}.json", side.receipt.id));
    assert!(old_file.is_file());
    assert!(side_file.is_file());
    assert_eq!(store.full_receipt(&side.receipt.id).unwrap().replaces, vec![old.receipt.id.clone()]);
    let candidates = store.receipts("unit");
    assert_eq!(candidates.len(), 1);
    assert_eq!(answer_on_platform(&candidates, &key_of(&old.receipt), &CheckRules::default(), &platform)
        .answer.unwrap().receipt.id, side.receipt.id);

    let (plain, _, _) = receipt(RunScope::Whole, &platform, 3, Verdict::Proven);
    let mut changed = plain.receipt;
    changed.code.before = "different".into();
    changed.code.after = "different".into();
    let next = seal_receipt_built(changed, "build-one");
    let (next, _) = publish_fixture(&mut store, &next, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(!old_file.exists());
    assert!(!side_file.exists());
    assert!(folder.join(format!("{}.json", next.receipt.id)).is_file());
}

#[test]
fn remove_agreeing_keeps_both_valid_merged_receipts() {
    let repo = TempDir::new().unwrap();
    let platform = current_platform();
    let (first, _, _) = receipt(RunScope::Whole, &platform, 1, Verdict::Proven);
    let (second, _, _) = receipt(RunScope::Whole, &platform, 2, Verdict::Proven);
    let first = seal_receipt_built(first.receipt, "build-one");
    let second = seal_receipt_built(second.receipt, "build-one");
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    for item in [&first, &second] {
        fs::write(folder.join(format!("{}.json", item.receipt.id)), &item.text).unwrap();
    }
    let mut store = open_store(repo.path()).unwrap();
    assert_eq!(store.remove_agreeing("unit", &key_of(&first.receipt)).unwrap(), Vec::<String>::new());
    for item in [&first, &second] {
        assert!(folder.join(format!("{}.json", item.receipt.id)).is_file());
    }
}

#[test]
fn write_back_keeps_newer_other_key_and_older_valid_same_key() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let platform = current_platform();
    let (plain, _, names) = receipt(RunScope::Whole, &platform, 2, Verdict::Proven);
    let written = seal_receipt_built(plain.receipt, "build-one");
    let (written, _) =
        publish_fixture(&mut store, &written, &names, RunScope::Whole, b"", &json!([{"name": "suite::one"}, {"name": "suite::two"}])).unwrap();
    let (plain, _, _) = receipt(RunScope::Whole, &platform, 3, Verdict::Proven);
    let mut changed = plain.receipt;
    changed.code.before = "different".into();
    changed.code.after = "different".into();
    let newer = seal_receipt_built(changed, "build-one");
    let (newer, _) = publish_fixture(&mut store, &newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (plain, _, _) = receipt(RunScope::Whole, &platform, 1, Verdict::Proven);
    let older = seal_receipt_built(plain.receipt, "other-build");
    let folder = repo.path().join("validation/jin/unit");
    fs::write(folder.join(format!("{}.json", older.receipt.id)), &older.text).unwrap();
    store.refresh().unwrap();

    let narrowing = Narrowing { build: Some("build-one".into()), ..Default::default() };
    assert!(store.write_back_narrowed_locked_parallel(&written.receipt.id, &narrowing, false, Duration::ZERO, &mut |_| {}).unwrap());
    for item in [&written, &newer, &older] {
        assert_eq!(fs::read_to_string(folder.join(format!("{}.json", item.receipt.id))).unwrap(), item.text);
    }
}
