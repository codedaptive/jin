use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::{open_store, publish_fixture};

#[test]
fn a_receipt_another_store_published_is_seen_after_refresh() {
    let repo = TempDir::new().unwrap();
    let mut first = open_store(repo.path()).unwrap();
    let mut second = open_store(repo.path()).unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (sealed, _) = publish_fixture(&mut first, &sealed, &names, RunScope::Failed, b"", &json!({})).unwrap();
    assert!(second.receipts("unit").is_empty());
    second.refresh().unwrap();
    let ids: Vec<_> = second.receipts("unit").into_iter().map(|stored| stored.receipt.id).collect();
    assert_eq!(ids, vec![sealed.receipt.id]);
}
