use std::fs;

use tempfile::TempDir;

use super::super::{open_store_mode, ReceiptsMode};
use super::TestTimesError;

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
