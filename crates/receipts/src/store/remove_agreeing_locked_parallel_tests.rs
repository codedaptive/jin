use std::fs;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::key::ReceiptKey;
use crate::platform::current_platform;
use crate::receipt::{seal_receipt_built, RunScope, Verdict};
use crate::store::open_store;

const BUILD: &str = "build-one";

#[test]
fn remove_agreeing_locked_parallel_removes_the_older_unsigned_receipt_and_keeps_the_agreeing_one() {
    // Each row: the check's `parallel` flag. Either way the same receipts go and stay.
    for parallel in [true, false] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (unsigned, _) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::old"]);
        let (agreeing, _) = test_receipt("unit", &current_platform(), 2, Verdict::Proven, &["t::agree"]);
        let agreeing = seal_receipt_built(agreeing.receipt, BUILD);
        let (newer, names) = test_receipt("unit", &current_platform(), 3, Verdict::Proven, &["t::new"]);
        let newer = seal_receipt_built(newer.receipt, BUILD);
        store.publish(&newer, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let folder = repo.path().join("validation/jin/unit");
        for (sealed, names) in [(&unsigned, "t::old\n"), (&agreeing, "t::agree\n")] {
            fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
            fs::write(folder.join(format!("tests-{}.txt", sealed.receipt.tests.list)), names).unwrap();
        }
        store.refresh().unwrap();
        let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };

        let removed =
            store.remove_agreeing_locked_parallel("unit", &key, parallel, Duration::ZERO, &mut |_| {}).unwrap();

        assert_eq!(removed, vec![unsigned.receipt.id.clone()], "parallel {parallel}");
        assert!(!folder.join(format!("{}.json", unsigned.receipt.id)).exists(), "parallel {parallel}");
        assert!(folder.join(format!("{}.json", agreeing.receipt.id)).is_file(), "parallel {parallel}");
        assert!(folder.join(format!("{}.json", newer.receipt.id)).is_file(), "parallel {parallel}");
    }
}
