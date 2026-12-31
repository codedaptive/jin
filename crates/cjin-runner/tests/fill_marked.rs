// codechi:test zit
use cjin_runner::{fill_marked, FILLING};
use std::cell::Cell;
use std::fs;

#[test]
fn fill_marked_handles_success_failure_and_unwritable_destination() {
    for (row, exists, fill_result, expected) in [
        ("successful fill", true, true, true),
        ("failed fill", true, false, false),
        ("missing destination", false, false, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let into = dir.path().join("copy");
        if exists {
            fs::create_dir(&into).unwrap();
            fs::write(into.join(".cjin-lock"), "lock").unwrap();
        }
        let called = Cell::new(false);
        let result = fill_marked(&into, &[".cjin-lock"], || {
            called.set(true);
            assert!(into.join(FILLING).is_file(), "{row}");
            fs::write(into.join("product"), "contents").unwrap();
            fill_result
        });

        assert_eq!(result.unwrap(), expected, "{row}");
        assert_eq!(called.get(), exists, "{row}");
        assert_eq!(into.join("product").exists(), expected, "{row}");
        assert!(!into.join(FILLING).exists(), "{row}");
        assert_eq!(into.join(".cjin-lock").exists(), exists, "{row}");
    }
}
