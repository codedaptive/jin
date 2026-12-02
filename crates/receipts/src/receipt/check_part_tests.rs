use serde_json::json;

use super::CheckPart;

#[test]
fn its_json_keys_are_the_contract_names() {
    let part = CheckPart {
        id: "unit".into(),
        kind: "test".into(),
        level: None,
        definition: json!({"command": "make"}),
        definition_hash: "ab".into(),
    };
    assert_eq!(
        serde_json::to_value(&part).unwrap(),
        json!({"id": "unit", "kind": "test", "level": null, "definition": {"command": "make"}, "definition_hash": "ab"})
    );
}
