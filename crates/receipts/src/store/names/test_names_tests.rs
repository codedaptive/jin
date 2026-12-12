use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};
use crate::scrub::scrub_test_name;

use super::{open_store, publish_fixture};

#[test]
fn test_names_returns_the_scrubbed_names_only_when_they_hash_to_the_receipts_list() {
    let secret = scrub_test_name("password=hunter2");
    let names = |list: &[&str]| list.iter().map(|name| (*name).to_owned()).collect::<Vec<String>>();
    for (case, listed, results, remove_results, expected) in [
        (
            "match",
            vec![secret.as_str(), "t::a", "t::b"],
            json!([{"name": "t::b"}, {"name": "password=hunter2"}, {"name": "t::a"}, {"name": "t::b"}]),
            false,
            Some(names(&[secret.as_str(), "t::a", "t::b"])),
        ),
        ("hash mismatch", vec!["t::a"], json!([{"name": "t::a"}, {"name": "t::b"}]), false, None),
        ("malformed entry", vec!["t::a"], json!([{"name": "t::a"}, {"name": 3}]), false, None),
        ("missing results file", vec!["t::a"], json!([{"name": "t::a"}]), true, None),
    ] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (sealed, listed) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &listed);
        let (sealed, _) = publish_fixture(&mut store, &sealed, &listed, RunScope::Failed, b"", &results).unwrap();
        let id = sealed.receipt.id;
        if remove_results {
            fs::remove_file(repo.path().join(format!(".jin/results/{id}.json"))).unwrap();
        }
        assert_eq!(store.test_names(&id), expected, "{case}");
    }
}
