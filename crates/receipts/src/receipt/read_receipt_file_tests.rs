use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};
use tempfile::TempDir;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{
    read_full_receipt_file, read_receipt_file, seal_full_receipt, seal_receipt, FullReceipt, Reach, ReceiptFileError,
    RECEIPT_TEXT_PARSES,
};

fn write(dir: &TempDir, name: &str, text: &str) -> PathBuf {
    let path = dir.path().join(name);
    fs::write(&path, text).unwrap();
    path
}

#[test]
fn a_sealed_receipt_under_its_id_reads_back() {
    let dir = TempDir::new().unwrap();
    let sealed = seal_receipt(fixture_receipt());
    let path = write(&dir, "56435e1292a2fa4e.json", &sealed.text);
    assert_eq!(read_receipt_file(&path).unwrap(), sealed.receipt);
}

#[test]
fn a_sealed_full_receipt_with_a_reach_member_reads_back_whole_under_its_id() {
    let dir = TempDir::new().unwrap();
    let mut receipt = fixture_receipt();
    receipt.selection = "reach".into();
    receipt.reach = Some(Reach {
        base: "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0".into(),
        tests: vec!["tests/a.rs".into()],
        base_receipt: json!({"id": "6eaa04fe3e6e095c", "time": {"wall_seconds": 1.25}}),
        completeness: Vec::new(),
    });
    let full = FullReceipt { receipt, numbers: vec![], reproduces: None, replaces: vec![], settles: vec![], skipped_tests: vec![], not_counted: false };
    let sealed = seal_full_receipt(full.clone()).unwrap();
    let path = write(&dir, &format!("{}.json", sealed.receipt.id), &sealed.text);
    let back = read_full_receipt_file(&path).unwrap();
    assert_eq!(back, FullReceipt { receipt: sealed.receipt.clone(), ..full });
    assert_eq!(back.receipt.reach.unwrap().base_receipt["time"]["wall_seconds"], json!(1.25));
    assert_eq!(read_receipt_file(&path).unwrap(), sealed.receipt);
}

#[test]
fn a_renamed_receipt_is_a_name_mismatch() {
    let dir = TempDir::new().unwrap();
    let path = write(&dir, "0000000000000000.json", &seal_receipt(fixture_receipt()).text);
    let expected = ReceiptFileError::NameMismatch {
        path: path.clone(),
        name: "0000000000000000".into(),
        text_id: FIXTURE_ID.into(),
    };
    assert_eq!(read_receipt_file(&path), Err(expected));
}

#[test]
fn an_edited_receipt_under_its_old_name_is_a_name_mismatch() {
    let dir = TempDir::new().unwrap();
    let mut value: Value = serde_json::from_str(&seal_receipt(fixture_receipt()).text).unwrap();
    value["outcome"]["verdict"] = json!("proven");
    let path = write(&dir, "56435e1292a2fa4e.json", &value.to_string());
    match read_receipt_file(&path) {
        Err(ReceiptFileError::NameMismatch { path: named, name, text_id }) => {
            assert_eq!(named, path);
            assert_eq!(name, FIXTURE_ID);
            assert_ne!(text_id, FIXTURE_ID);
        }
        other => panic!("expected NameMismatch, got {other:?}"),
    }
}

#[test]
fn an_edited_id_field_is_a_name_mismatch() {
    let dir = TempDir::new().unwrap();
    let mut value: Value = serde_json::from_str(&seal_receipt(fixture_receipt()).text).unwrap();
    value["id"] = json!("0000000000000000");
    let path = write(&dir, "56435e1292a2fa4e.json", &value.to_string());
    assert!(matches!(read_receipt_file(&path), Err(ReceiptFileError::NameMismatch { .. })));
}

#[test]
fn text_that_is_not_json_is_not_json() {
    let dir = TempDir::new().unwrap();
    let path = write(&dir, "56435e1292a2fa4e.json", "{\"half\": ");
    assert_eq!(read_receipt_file(&path), Err(ReceiptFileError::NotJson { path }));
}

#[test]
fn a_matching_name_on_the_wrong_shape_is_a_bad_shape() {
    // The id of {"foo":1}: printf '{"foo":1}' | shasum -a 256, first 16 hex.
    let dir = TempDir::new().unwrap();
    let path = write(&dir, "37a76343c8e3c695.json", r#"{"id":"37a76343c8e3c695","foo":1}"#);
    assert!(matches!(read_receipt_file(&path), Err(ReceiptFileError::BadShape { path: named, .. }) if named == path));
}

#[test]
fn a_missing_file_is_an_io_error_naming_it() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("56435e1292a2fa4e.json");
    assert!(matches!(read_receipt_file(&path), Err(ReceiptFileError::Io { path: named, .. }) if named == path));
}

#[test]
fn each_reader_parses_its_file_once() {
    let dir = TempDir::new().unwrap();
    let path = write(&dir, "56435e1292a2fa4e.json", &seal_receipt(fixture_receipt()).text);
    type Reader = fn(&std::path::Path) -> bool;
    let rows: [(&str, Reader); 2] = [
        ("read_receipt_file", |path| read_receipt_file(path).is_ok()),
        ("read_full_receipt_file", |path| read_full_receipt_file(path).is_ok()),
    ];
    for (case, read) in rows {
        let before = RECEIPT_TEXT_PARSES.with(|parses| parses.get());
        assert!(read(&path), "{case}");
        assert_eq!(RECEIPT_TEXT_PARSES.with(|parses| parses.get()) - before, 1, "{case}");
    }
}
