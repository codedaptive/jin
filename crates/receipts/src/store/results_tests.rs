use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::{open_store, publish_fixture};

#[test]
fn results_returns_published_values_only_for_readable_receipt_ids() {
    for (case, scope, missing_id) in [
        ("whole", Some(RunScope::Whole), ""),
        ("store-only", Some(RunScope::Failed), ""),
        ("unknown id", None, "fedcba9876543210"),
        ("malformed id", None, "../x"),
    ] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let results = json!([
            {"name": "t::a", "outcome": "skipped", "reason": "not supported"},
            {"name": "t::b", "outcome": "passed", "duration_ms": 12}
        ]);
        let (id, expected) = if let Some(scope) = scope {
            let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a", "t::b"]);
            let (sealed, _) = publish_fixture(&mut store, &sealed, &names, scope, b"", &results).unwrap();
            (sealed.receipt.id, Some(results))
        } else {
            // A traversal would find valid JSON here if the malformed id were not rejected.
            fs::write(repo.path().join(".jin/x.json"), b"[]").unwrap();
            (missing_id.to_owned(), None)
        };
        assert_eq!(store.results(&id), expected, "{case}");
    }
}
