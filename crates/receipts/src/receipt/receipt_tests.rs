use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::{verdict_answers, Receipt, Verdict};

#[test]
fn its_default_is_blank_and_broken_and_struct_update_keeps_the_rest() {
    let blank = Receipt::default();
    let named = Receipt { id: "x".into(), ..Default::default() };
    let rows = [
        ("default id", blank.id.as_str(), ""),
        ("updated id", named.id.as_str(), "x"),
        ("updated platform", named.platform.as_str(), ""),
        ("updated check id", named.check.id.as_str(), ""),
    ];
    for (row, got, want) in rows {
        assert_eq!(got, want, "{row}");
    }
    assert_eq!(Receipt { id: String::new(), ..named }, blank, "struct update changed only id");
    assert_eq!(blank.time.started_ms, 0);
    assert_eq!(blank.outcome.verdict, Verdict::Broken);
    assert!(!verdict_answers(blank.outcome.verdict), "a default receipt never answers");
}

#[test]
fn its_json_has_the_contract_keys_and_reads_back_whole() {
    let mut expected: serde_json::Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    expected["id"] = serde_json::json!("");
    let receipt = fixture_receipt();
    assert_eq!(serde_json::to_value(&receipt).unwrap(), expected);
    let back: Receipt = serde_json::from_value(expected).unwrap();
    assert_eq!(back, receipt);
}

#[test]
fn build_and_signature_are_left_out_when_none_and_written_when_set() {
    let unsigned = serde_json::to_value(fixture_receipt()).unwrap();
    assert!(unsigned.get("build").is_none() && unsigned.get("signature").is_none(), "{unsigned}");
    let signed = Receipt { build: Some("b1".into()), signature: Some("s1".into()), ..fixture_receipt() };
    let value = serde_json::to_value(&signed).unwrap();
    assert_eq!((&value["build"], &value["signature"]), (&serde_json::json!("b1"), &serde_json::json!("s1")));
    assert_eq!(serde_json::from_value::<Receipt>(value).unwrap(), signed);
}
