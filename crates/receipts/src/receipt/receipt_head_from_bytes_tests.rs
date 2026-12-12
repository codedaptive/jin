use std::collections::BTreeMap;
use std::path::PathBuf;

use super::fixture_receipt::fixture_receipt;
use super::{
    receipt_from_bytes, receipt_head_from_bytes, seal_full_receipt, seal_receipt, FullReceipt, ReceiptFileError,
    RECEIPT_TEXT_PARSES,
};

#[test]
fn receipt_head_from_bytes_keeps_fields_and_refuses_the_same_bytes() {
    let mut fixture = fixture_receipt();
    fixture.code.files = BTreeMap::from([
        ("src/a.rs".into(), "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        ("src/b.rs".into(), "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()),
    ]);
    let sealed = super::legacy_with_files(seal_receipt(fixture));
    let folder = PathBuf::from("validation/jin/unit");
    let path = folder.join(format!("{}.json", sealed.receipt.id));
    let mut expected = sealed.receipt.clone();
    expected.code.files = BTreeMap::new();
    let head = receipt_head_from_bytes(&path, sealed.text.as_bytes()).unwrap();
    assert_eq!(head.without_files, expected);
    assert_eq!(head.folder, folder);

    let wrong = folder.join("0000000000000000.json");
    type Row<'a> = (&'a str, PathBuf, &'a [u8], ReceiptFileError);
    let malformed_path = folder.join("37a76343c8e3c695.json");
    let malformed = br#"{"id":"37a76343c8e3c695","foo":1}"#;
    let rows: [Row<'_>; 2] = [
        ("not JSON", path.clone(), b"{ half", ReceiptFileError::NotJson { path }),
        ("wrong name", wrong.clone(), sealed.text.as_bytes(), ReceiptFileError::NameMismatch {
            path: wrong, name: "0000000000000000".into(), text_id: sealed.receipt.id.clone(),
        }),
    ];
    for (case, path, bytes, expected) in rows {
        let error = receipt_head_from_bytes(&path, bytes).unwrap_err();
        assert_eq!(error, expected, "{case}");
        assert_eq!(error, receipt_from_bytes(&path, bytes).unwrap_err(), "{case}");
    }
    let error = receipt_head_from_bytes(&malformed_path, malformed).unwrap_err();
    assert!(matches!(&error, ReceiptFileError::BadShape { path, .. } if path.as_path() == malformed_path.as_path()));
    assert_eq!(error, receipt_from_bytes(&malformed_path, malformed).unwrap_err(), "bad shape");
}

#[test]
fn a_head_and_its_replaces_come_from_one_parse() {
    let full = FullReceipt { receipt: fixture_receipt(), replaces: vec!["0123456789abcdef".into()], ..Default::default() };
    let sealed = seal_full_receipt(full).unwrap();
    let path = PathBuf::from(format!("validation/jin/unit/{}.json", sealed.receipt.id));
    let before = RECEIPT_TEXT_PARSES.with(|parses| parses.get());
    let head = receipt_head_from_bytes(&path, sealed.text.as_bytes()).unwrap();
    assert_eq!(RECEIPT_TEXT_PARSES.with(|parses| parses.get()) - before, 1);
    assert_eq!(head.replaces, vec!["0123456789abcdef".to_owned()]);
}
