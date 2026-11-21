use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::Receipt;

#[test]
fn its_json_has_the_contract_keys_and_reads_back_whole() {
    let mut expected: serde_json::Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    expected["id"] = serde_json::json!("");
    let receipt = fixture_receipt();
    assert_eq!(serde_json::to_value(&receipt).unwrap(), expected);
    let back: Receipt = serde_json::from_value(expected).unwrap();
    assert_eq!(back, receipt);
}
