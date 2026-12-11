use tempfile::TempDir;

use super::{open_store, open_store_mode, ReceiptsMode};

#[test]
fn the_store_keeps_the_mode_it_was_opened_with() {
    let repo = TempDir::new().unwrap();
    let rows = [
        ("local", open_store_mode(repo.path(), ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap().mode,
            ReceiptsMode::Local { ccjin: "0.5.8".into() }),
        ("shared", open_store_mode(repo.path(), ReceiptsMode::Shared).unwrap().mode, ReceiptsMode::Shared),
        ("open_store", open_store(repo.path()).unwrap().mode, ReceiptsMode::Shared),
    ];
    for (case, got, expected) in rows {
        assert_eq!(got, expected, "{case}");
    }
}
