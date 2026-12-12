use std::fs;

use tempfile::TempDir;

use super::super::{open_store_mode, ReceiptsMode};
use super::{TestTime, TestTimesError};

#[test]
fn drops_only_non_finite_test_times() {
    let id = "fedcba9876543210";
    let time = |name: &str, wall_seconds| TestTime { name: name.into(), wall_seconds };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let repo = TempDir::new().unwrap();
        let store = open_store_mode(repo.path(), ReceiptsMode::Shared).unwrap();
        store.write_test_times(id, &[time("a", 1.5), time("b", bad), time("c", 0.25)]).unwrap();
        assert_eq!(store.test_times(id), Some(vec![time("a", 1.5), time("c", 0.25)]), "{bad}");
    }
}

#[test]
fn rejected_writes_leave_no_test_times() {
    for (mode, id, expected) in [
        (ReceiptsMode::NotSettled, "fedcba9876543210", TestTimesError::NotSettled),
        (ReceiptsMode::NotSettled, "../x", TestTimesError::NotSettled),
        (ReceiptsMode::Shared, "../x", TestTimesError::NotAReceiptId("../x".into())),
    ] {
        let repo = TempDir::new().unwrap();
        let store = open_store_mode(repo.path(), mode).unwrap();
        assert_eq!(store.write_test_times(id, &[]), Err(expected), "{id}");
        assert_eq!(fs::read_dir(repo.path().join(".jin/results")).unwrap().count(), 0, "{id}");
        assert!(!repo.path().join(".jin/x.times.json").exists(), "{id}");
    }
}
