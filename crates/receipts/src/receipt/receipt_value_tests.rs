use super::fixture_receipt::fixture_receipt;
use super::receipt_value;

#[test]
fn the_value_keeps_its_keys_sorted() {
    let value = receipt_value(&fixture_receipt());
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        ["check", "code", "id", "log", "machine", "outcome", "platform", "selection", "tests", "time", "tools"]
    );
}
