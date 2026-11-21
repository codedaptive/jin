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
fn float_times_round_trip() {
    let cases: &[(&str, f64)] = &[
        ("51.248178375505404", 51.248178375505404),
        ("-93.31137037688033", -93.31137037688033),
        ("-36.573994842753436", -36.573994842753436),
        ("52.314008204106244", 52.314008204106244),
        ("97.45365320034685", 97.45365320034685),
        ("2.0030397744267762e-253", 2.0030397744267762e-253),
        ("7.101215824554616e260", 7.101215824554616e260),
        ("1.769268377902049e74", 1.769268377902049e74),
        ("-1.6727517818542075e58", -1.6727517818542075e58),
        ("3.9287532173373315e299", 3.9287532173373315e299),
    ];
    let mut failures = Vec::new();
    for &(literal, value) in cases {
        let mut fixture = fixture_receipt();
        fixture.time.wall_seconds = value;
        fixture.time.cpu_seconds = value;
        let sealed = seal_receipt(fixture);
        let path = format!("validation/tensile/unit/{}.json", sealed.receipt.id);
        match receipt_from_bytes(Path::new(&path), sealed.text.as_bytes()) {
            Ok(receipt) if receipt.id == sealed.receipt.id
                && receipt.time.wall_seconds.to_bits() == value.to_bits()
                && receipt.time.cpu_seconds.to_bits() == value.to_bits() => {}
            result => failures.push(format!("{literal}: {result:?}")),
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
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
