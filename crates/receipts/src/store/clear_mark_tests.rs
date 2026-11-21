use tempfile::TempDir;

use crate::key::ReceiptKey;

use super::open_store;

#[test]
fn a_cleared_mark_is_gone_and_clearing_again_is_fine() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let mark = store.mark_start("unit", &key).unwrap();
    store.clear_mark(&mark).unwrap();
    assert!(!mark.exists());
    assert!(store.clear_mark(&mark).is_ok());
}
