use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use super::open_store;

#[test]
fn kept_digests_returns_the_sidecar_map_only_for_a_readable_receipt_id() {
    let two = BTreeMap::from([("src/a.rs".to_owned(), "d1".to_owned()), ("src/b.rs".to_owned(), "d2".to_owned())]);
    let rows = [
        ("a map of strings", "0123456789abcdef", Some(r#"{"src/a.rs":"d1","src/b.rs":"d2"}"#), Some(two)),
        ("an empty map", "0123456789abcdef", Some("{}"), Some(BTreeMap::new())),
        ("missing", "0123456789abcdef", None, None),
        ("not json", "0123456789abcdef", Some("{"), None),
        ("not a map of strings", "0123456789abcdef", Some(r#"{"src/a.rs":1}"#), None),
        ("a list", "0123456789abcdef", Some(r#"["src/a.rs"]"#), None),
        ("not an id's form", "../x", Some("{}"), None),
        ("upper-case hex", "0123456789ABCDEF", Some("{}"), None),
    ];
    for (case, id, text, expected) in rows {
        let repo = TempDir::new().unwrap();
        let store = open_store(repo.path()).unwrap();
        if let Some(text) = text {
            fs::write(repo.path().join(format!(".jin/digests/{id}.json")), text).unwrap();
        }
        assert_eq!(store.kept_digests(id), expected, "{case}");
    }
}
