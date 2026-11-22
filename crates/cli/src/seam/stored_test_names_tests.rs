use super::stored_test_names::stored_test_names;
use serde_json::json;

fn list_of(names: &[&str]) -> String {
    receipts::test_list_hash(&names.iter().map(|name| name.to_string()).collect::<Vec<_>>())
}

#[test]
fn stored_test_names_reads_names_that_hash_to_the_list() {
    let entry = |name: &str| json!({"name": name, "outcome": "passed", "place": null, "message": null});
    for (case, results, list, expected) in [
        ("matching, unsorted with a repeat", json!([entry("t_b"), entry("t_a"), entry("t_b")]), list_of(&["t_a", "t_b"]),
            Some(vec!["t_a", "t_b"])),
        // receipts' own example: `password=hunter2` scrubs to `secret-42c842031e73fa74`.
        ("a secret-looking name, scrubbed", json!([entry("password=hunter2"), entry("t_a")]),
            list_of(&["secret-42c842031e73fa74", "t_a"]), Some(vec!["secret-42c842031e73fa74", "t_a"])),
        ("null", json!(null), list_of(&["t_a"]), None),
        ("not an array", json!({"name": "t_a"}), list_of(&["t_a"]), None),
        ("an entry without a string name", json!([entry("t_a"), {"name": 7}]), list_of(&["t_a"]), None),
        ("names that are not the list's", json!([entry("t_other")]), list_of(&["t_a"]), None),
    ] {
        let expected = expected.map(|names: Vec<&str>| names.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(stored_test_names(&results, &list), expected, "{case}");
    }
}
