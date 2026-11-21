use serde_json::json;

use super::command_words::command_words;

#[test]
fn command_words_reads_run_only_as_an_array_of_strings() {
    let words = |ws: &[&str]| Some(ws.iter().map(|w| w.to_string()).collect::<Vec<_>>());
    let rows = [
        ("array of strings", json!({"run": ["cargo", "test", "-q"]}), words(&["cargo", "test", "-q"])),
        ("empty array", json!({"run": []}), words(&[])),
        ("run absent", json!({"id": "unit"}), None),
        ("run a string, not an array", json!({"run": "cargo test"}), None),
        ("an array holding a number", json!({"run": ["cargo", 1]}), None),
    ];
    for (name, definition, expected) in rows {
        assert_eq!(command_words(&definition), expected, "row: {name}");
    }
}
