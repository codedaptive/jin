use std::path::PathBuf;

use serde_json::json;

use crate::receipt::ReceiptFileError;

use super::{RefusedCopy, StoreIndex};

#[test]
fn the_index_file_holds_the_version_fingerprint_receipts_and_refusals() {
    let copy = RefusedCopy {
        check_folder: "unit".into(),
        id: "0000000000000000".into(),
        error: ReceiptFileError::NotJson { path: PathBuf::from(".jin/receipts/unit/0000000000000000.json") },
    };
    let index = StoreIndex {
        version: StoreIndex::VERSION,
        fingerprint: "f1".into(),
        receipts: Vec::new(),
        refused: vec!["a: not JSON".into()],
        refused_copies: vec![copy],
    };
    let text = serde_json::to_string(&index).unwrap();
    assert!(text.starts_with(r#"{"version":1,"#), "version is the first member: {text}");
    assert_eq!(
        serde_json::to_value(&index).unwrap(),
        json!({
            "version": 1,
            "fingerprint": "f1",
            "receipts": [],
            "refused": ["a: not JSON"],
            "refused_copies": [{
                "check_folder": "unit",
                "id": "0000000000000000",
                "error": {"NotJson": {"path": ".jin/receipts/unit/0000000000000000.json"}},
            }],
        })
    );
}

#[test]
fn text_without_a_fingerprint_is_not_an_index() {
    assert!(serde_json::from_str::<StoreIndex>(r#"{"version": 1, "receipts": [], "refused": [], "refused_copies": []}"#)
        .is_err());
}
