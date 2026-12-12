use std::fs;

use receipts::{check_dir, current_platform, open_store, RunScope, TestTime, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::{store::publish_fixture, support::receipt};

#[test]
fn test_times_round_trip_without_changing_receipts() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, _, names) = receipt(RunScope::Whole, &current_platform(), 100, Verdict::Proven);
    let (sealed, published) = publish_fixture(
        &mut store, &sealed, &names, RunScope::Whole, b"", &json!([{ "name": "suite::one" }, { "name": "suite::two" }]),
    ).unwrap();
    let id = sealed.receipt.id;
    let shared = check_dir(repo.path(), "unit").join(format!("{id}.json"));
    let kept = repo.path().join(".jin/receipts").join(shared.parent().unwrap().file_name().unwrap()).join(format!("{id}.json"));
    let mut receipt_files = vec![(kept.clone(), fs::read(&kept).unwrap())];
    if published.shared {
        receipt_files.push((shared.clone(), fs::read(&shared).unwrap()));
    }

    let times = vec![
        TestTime { name: "unittests src/lib.rs".into(), wall_seconds: 12.375 },
        TestTime { name: "tests/zone.rs".into(), wall_seconds: 3.5 },
        TestTime { name: "unittests src/lib.rs".into(), wall_seconds: 0.25 },
    ];
    store.write_test_times(&id, &times).unwrap();
    assert_eq!(store.test_times(&id), Some(times));
    for (path, before) in receipt_files {
        let after = fs::read(path).unwrap();
        assert_eq!(after, before);
        let text = std::str::from_utf8(&after).unwrap();
        assert!(!text.contains("unittests src/lib.rs"));
        assert!(!text.contains("12.375"));
    }
}
