use serde_json::json;

use super::ReceiptKey;

#[test]
fn its_json_keys_are_code_and_definition() {
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    assert_eq!(serde_json::to_value(&key).unwrap(), json!({"code": "c0de", "definition": "ab12"}));
    let back: ReceiptKey = serde_json::from_value(json!({"code": "c0de", "definition": "ab12"})).unwrap();
    assert_eq!(back, key);
}
