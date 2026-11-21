use std::path::Path;

use serde_json::{json, Value};

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{receipt_from_bytes, seal_receipt, ReceiptFileError};

const NAMED: &str = "validation/tensile/unit/6eaa04fe3e6e095c.json";

fn sealed_value() -> Value {
    serde_json::from_str(&seal_receipt(fixture_receipt()).text).unwrap()
}

#[test]
fn sealed_bytes_under_their_id_read_back() {
    let sealed = seal_receipt(fixture_receipt());
    let receipt = receipt_from_bytes(Path::new(NAMED), sealed.text.as_bytes()).unwrap();
    assert_eq!(receipt.id, FIXTURE_ID);
    assert_eq!(receipt, sealed.receipt);
}

#[test]
fn bytes_under_another_name_are_a_name_mismatch_naming_the_path() {
    let path = Path::new("validation/tensile/unit/0000000000000000.json");
    let expected = ReceiptFileError::NameMismatch {
        path: path.to_path_buf(),
        name: "0000000000000000".into(),
        text_id: FIXTURE_ID.into(),
    };
    assert_eq!(receipt_from_bytes(path, seal_receipt(fixture_receipt()).text.as_bytes()), Err(expected));
}

#[test]
fn edited_bytes_under_the_old_name_are_a_name_mismatch() {
    let mut value = sealed_value();
    value["outcome"]["verdict"] = json!("proven");
    match receipt_from_bytes(Path::new(NAMED), value.to_string().as_bytes()) {
        Err(ReceiptFileError::NameMismatch { path, name, text_id }) => {
            assert_eq!(path, Path::new(NAMED));
            assert_eq!(name, FIXTURE_ID);
            assert_ne!(text_id, FIXTURE_ID);
        }
        other => panic!("expected NameMismatch, got {other:?}"),
    }
}

#[test]
fn an_edited_id_field_is_a_name_mismatch() {
    let mut value = sealed_value();
    value["id"] = json!("0000000000000000");
    let got = receipt_from_bytes(Path::new(NAMED), value.to_string().as_bytes());
    assert!(matches!(got, Err(ReceiptFileError::NameMismatch { .. })), "{got:?}");
}

#[test]
fn bytes_that_are_not_json_are_not_json() {
    let got = receipt_from_bytes(Path::new(NAMED), b"{\"half\": ");
    assert_eq!(got, Err(ReceiptFileError::NotJson { path: NAMED.into() }));
}

#[test]
fn bytes_that_are_not_utf8_are_not_json() {
    let got = receipt_from_bytes(Path::new(NAMED), &[0xff, 0xfe, b'{', b'}']);
    assert_eq!(got, Err(ReceiptFileError::NotJson { path: NAMED.into() }));
}

#[test]
fn a_matching_name_on_the_wrong_shape_is_a_bad_shape() {
    // The id of {"foo":1}: printf '{"foo":1}' | shasum -a 256, first 16 hex.
    let path = Path::new("validation/tensile/unit/37a76343c8e3c695.json");
    let got = receipt_from_bytes(path, br#"{"id":"37a76343c8e3c695","foo":1}"#);
    assert!(matches!(&got, Err(ReceiptFileError::BadShape { path: named, .. }) if named == path), "{got:?}");
}
