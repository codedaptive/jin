use std::fs;
use std::time::Duration;

use tempfile::TempDir;

use super::run_under_lock::run_under_lock;
use crate::{open_store, Narrowing, PublishError, ReceiptKey, RunError, STORE_DIR};

#[test]
fn refused_publish_survives_failed_mark_cleanup() {
    let repo = TempDir::new().unwrap();
    let result = run_under_lock(
        &mut open_store(repo.path()).unwrap(),
        "unit",
        &ReceiptKey { code: "c0de".into(), definition: "ab12".into() },
        &Narrowing::default(),
        false,
        Duration::from_millis(1),
        &mut |_| {},
        |_| Ok(()),
        |_, ()| {
            let marks = repo.path().join(STORE_DIR).join("marks");
            let mark = fs::read_dir(marks).unwrap().next().unwrap().unwrap().path();
            fs::remove_file(&mark).unwrap();
            fs::create_dir(&mark).unwrap();
            Err(PublishError::NotSettled)
        },
    );
    assert_eq!(result, Err(RunError::Publish(PublishError::NotSettled)));
}
