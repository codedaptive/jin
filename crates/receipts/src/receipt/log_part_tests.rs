use serde_json::json;

use super::LogPart;

#[test]
fn its_json_keys_are_the_contract_names() {
    let part = LogPart { chars: 10, hash: "ffee".into() };
    assert_eq!(serde_json::to_value(&part).unwrap(), json!({"chars": 10, "hash": "ffee"}));
}
