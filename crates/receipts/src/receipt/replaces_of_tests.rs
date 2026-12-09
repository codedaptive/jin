use serde_json::{json, Value};

use super::replaces_of;

#[test]
fn replaces_of_reads_the_named_ids_or_none() {
    let rows: [(&str, Value, Vec<String>); 7] = [
        ("two ids", json!({"id":"a","replaces":["0123456789abcdef","fedcba9876543210"]}),
            vec!["0123456789abcdef".into(), "fedcba9876543210".into()]),
        ("empty list", json!({"id":"a","replaces":[]}), vec![]),
        ("absent", json!({"id":"a","outcome":{"verdict":"proven"}}), vec![]),
        ("null", json!({"id":"a","replaces":null}), vec![]),
        ("not a list", json!({"id":"a","replaces":"0123456789abcdef"}), vec![]),
        ("not strings", json!({"id":"a","replaces":[1,2]}), vec![]),
        ("not an object", json!([1, 2]), vec![]),
    ];
    for (case, value, expected) in rows {
        assert_eq!(replaces_of(&value), expected, "{case}");
    }
}
