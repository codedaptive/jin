use serde_json::Value;

use super::fixture_receipt::fixture_receipt;
use super::{RunScope, StoredReceipt};

#[test]
fn its_json_keys_are_the_contract_names_and_it_reads_back() {
    let stored = StoredReceipt { receipt: fixture_receipt(), scope: RunScope::NoCheckFile, in_directory: false };
    let value = serde_json::to_value(&stored).unwrap();
    let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["in_directory", "receipt", "scope"]);
    assert_eq!(value["scope"], Value::from("no check file"));
    assert_eq!(value["in_directory"], Value::from(false));
    assert_eq!(serde_json::from_value::<StoredReceipt>(value).unwrap(), stored);
}
