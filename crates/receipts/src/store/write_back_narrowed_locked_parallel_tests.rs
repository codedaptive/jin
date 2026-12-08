use std::fs;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::lookup::Narrowing;
use crate::platform::current_platform;
use crate::receipt::{seal_receipt, seal_receipt_built, RunScope, SealedReceipt, Verdict};
use crate::store::{open_store, publish_fixture};

/// A proven receipt of check `unit` on this platform with covered code `code` (its key's code).
fn of_code(started_ms: u64, code: &str, name: &str) -> (SealedReceipt, Vec<String>) {
    let (sealed, names) = test_receipt("unit", &current_platform(), started_ms, Verdict::Proven, &[name]);
    let mut receipt = sealed.receipt;
    receipt.code.before = code.into();
    receipt.code.after = code.into();
    (seal_receipt(receipt), names)
}

#[test]
fn a_parallel_write_back_removes_an_older_other_key_receipt_and_leaves_a_newer_one() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (a, names) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::a"]);
    let a = seal_receipt_built(a.receipt, "build-one");
    let (a, _) = publish_fixture(&mut store, &a, &names, RunScope::Whole, b"", &json!([{"name": "t::a"}])).unwrap();
    // Of other code and started before `a`: its whole run takes `a` out of the directory.
    let (older, names) = of_code(1, "d1ff", "t::o");
    let (older, _) =
        publish_fixture(&mut store, &older, &names, RunScope::Whole, b"", &json!([{"name": "t::o"}])).unwrap();
    // Of other code and started after `a`, put in the directory as a pull would.
    let (newer, _) = of_code(5, "e0e0", "t::n");
    let folder = repo.path().join("validation/jin/unit");
    fs::write(folder.join(format!("{}.json", newer.receipt.id)), &newer.text).unwrap();
    assert!(!store.receipt(&a.receipt.id).unwrap().in_directory, "setup");

    let written = store
        .write_back_narrowed_locked_parallel(
            &a.receipt.id,
            &Narrowing::default(),
            true,
            Duration::from_millis(10),
            &mut |_| {},
        )
        .unwrap();

    assert!(written);
    assert_eq!(fs::read(folder.join(format!("{}.json", a.receipt.id))).unwrap(), a.text.as_bytes());
    assert!(!folder.join(format!("{}.json", older.receipt.id)).exists(), "older other-key receipt");
    assert!(folder.join(format!("{}.json", newer.receipt.id)).is_file(), "newer other-key receipt");
    assert!(store.receipt(&a.receipt.id).unwrap().in_directory);
}
