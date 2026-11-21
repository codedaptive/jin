use serde_json::json;

use super::StoreIndex;

#[test]
fn the_index_file_holds_the_fingerprint_receipts_and_refused_lines() {
    let index = StoreIndex { fingerprint: "f1".into(), receipts: Vec::new(), refused: vec!["a: not JSON".into()] };
    assert_eq!(
        serde_json::to_value(&index).unwrap(),
        json!({"fingerprint": "f1", "receipts": [], "refused": ["a: not JSON"]})
    );
}

#[test]
fn text_without_a_fingerprint_is_not_an_index() {
    assert!(serde_json::from_str::<StoreIndex>(r#"{"receipts": [], "refused": []}"#).is_err());
}
