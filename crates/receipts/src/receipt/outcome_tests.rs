use serde_json::json;

use super::{Outcome, Verdict};

#[test]
fn its_json_keys_are_the_contract_names() {
    let outcome = Outcome { verdict: Verdict::NotAvailable, reason: "no cargo".into(), exit_code: None };
    assert_eq!(
        serde_json::to_value(&outcome).unwrap(),
        json!({"verdict": "not available", "reason": "no cargo", "exit_code": null})
    );
}
