use std::path::PathBuf;

use super::fixture_receipt::fixture_receipt;
use super::{
    receipt_and_replaces_from_bytes, receipt_from_bytes, seal_full_receipt, seal_receipt, FullReceipt, Receipt,
    ReceiptFileError,
};

#[test]
fn receipt_and_replaces_from_bytes_gives_both_or_the_same_refusal() {
    let full = FullReceipt { receipt: fixture_receipt(), replaces: vec!["0123456789abcdef".into()], ..Default::default() };
    let with_replaces = seal_full_receipt(full).unwrap();
    let plain = seal_receipt(fixture_receipt());
    let named = |id: &str| PathBuf::from(format!("validation/jin/unit/{id}.json"));
    let half = named("6eaa04fe3e6e095c");
    type Row = (&'static str, PathBuf, Vec<u8>, Result<(Receipt, Vec<String>), ReceiptFileError>);
    let rows: [Row; 3] = [
        ("full receipt with replaces", named(&with_replaces.receipt.id), with_replaces.text.clone().into_bytes(),
            Ok((with_replaces.receipt.clone(), vec!["0123456789abcdef".into()]))),
        ("plain receipt", named(&plain.receipt.id), plain.text.clone().into_bytes(),
            Ok((plain.receipt.clone(), vec![]))),
        ("not JSON", half.clone(), b"{ half".to_vec(), Err(ReceiptFileError::NotJson { path: half })),
    ];
    for (case, path, bytes, expected) in rows {
        let got = receipt_and_replaces_from_bytes(&path, &bytes);
        assert_eq!(got, expected, "{case}");
        if let Err(error) = got {
            assert_eq!(error, receipt_from_bytes(&path, &bytes).unwrap_err(), "{case}: same refusal");
        }
    }
}

#[test]
fn a_text_that_repeats_replaces_is_a_bad_shape_for_the_head_reader() {
    let full = FullReceipt { receipt: fixture_receipt(), replaces: vec!["0123456789abcdef".into()], ..Default::default() };
    let sealed = seal_full_receipt(full).unwrap();
    let path = PathBuf::from(format!("validation/jin/unit/{}.json", sealed.receipt.id));
    let edited = sealed.text.replacen('{', r#"{"replaces": [],"#, 1);
    assert_ne!(edited, sealed.text, "the repeat is inserted");
    match receipt_and_replaces_from_bytes(&path, edited.as_bytes()) {
        Err(ReceiptFileError::BadShape { path: named, detail }) => {
            assert_eq!(named, path);
            assert!(detail.contains("`replaces`"), "{detail}");
        }
        got => panic!("repeated replaces: {got:?}"),
    }
}
