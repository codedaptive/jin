use receipts::{Receipt, RunScope, StoredReceipt};
use serde_json::{json, Value};

use super::adhoc_words::adhoc_words;

/// The definition a receipt of `ccjin run -- sh -c 'exit 0'` holds (spec s4: id the words joined by spaces, covering
/// the whole repository; `record::adhoc_check`: declared at the top `jin.toml`, no runner for `sh`, so a `command`
/// check, every other field empty, absent or false), with `change` applied.
fn adhoc_definition(change: &dyn Fn(&mut Value)) -> Value {
    let mut definition = json!({
        "id": "sh -c exit 0", "file": "jin.toml", "run": ["sh", "-c", "exit 0"], "kind": "command", "runner": null,
        "level": null, "cover": "repository", "starts": null, "also": [], "outside": [], "ignore": [], "env": {},
        "tools": [], "limit_secs": null, "results": null, "broken_when": [], "platforms": [], "fresh": null,
        "parallel": false, "numbers": [],
    });
    change(&mut definition);
    definition
}

#[test]
fn adhoc_words_reads_the_command_only_for_an_adhoc_check() {
    let words = |ws: &[&str]| ws.iter().map(|w| w.to_string()).collect::<Vec<_>>();
    let ran = words(&["sh", "-c", "exit 0"]);
    let none = words(&[]);
    let same = |_: &mut Value| {};
    let rows: Vec<(&str, RunScope, Value, Vec<String>)> = vec![
        ("no check file", RunScope::NoCheckFile, adhoc_definition(&same), ran.clone()),
        ("failed, the ad hoc definition", RunScope::Failed, adhoc_definition(&same), ran.clone()),
        ("failed, another id", RunScope::Failed, adhoc_definition(&|d| d["id"] = json!("unit")), none.clone()),
        ("failed, nested file", RunScope::Failed, adhoc_definition(&|d| d["file"] = json!("sub/x.toml")), none.clone()),
        ("failed, cover paths", RunScope::Failed, adhoc_definition(&|d| d["cover"] = json!(["src"])), none.clone()),
        ("failed, an env", RunScope::Failed, adhoc_definition(&|d| d["env"] = json!({"A": "1"})), none.clone()),
        ("whole", RunScope::Whole, adhoc_definition(&same), none.clone()),
        ("no check file, no run member", RunScope::NoCheckFile, json!({"id": "x"}), none.clone()),
    ];
    for (name, scope, definition, expected) in rows {
        let mut receipt = Receipt::default();
        receipt.check.definition = definition;
        let stored = StoredReceipt { receipt, scope, in_directory: false };
        assert_eq!(adhoc_words(&stored), expected, "row: {name}");
    }
}
