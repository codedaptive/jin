use std::path::Path;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID, OLD_FIXTURE_ID, OLD_FIXTURE_TEXT};
use super::{
    receipt_from_bytes, receipt_times, seal_receipt, Durations, ReceiptFileError, TimeAnswer, RECEIPT_TEXT_PARSES,
};

const NAMED: &str = "validation/jin/unit/56435e1292a2fa4e.json";

#[test]
fn sealed_bytes_under_their_id_read_back() {
    let sealed = seal_receipt(fixture_receipt());
    let receipt = receipt_from_bytes(Path::new(NAMED), sealed.text.as_bytes()).unwrap();
    assert_eq!(receipt.id, FIXTURE_ID);
    assert_eq!(receipt, sealed.receipt);
}

#[test]
fn old_text_without_flaky_or_other_load_keeps_its_id() {
    let text = OLD_FIXTURE_TEXT.replace(r#""log":{"#, &format!(r#""id":"{OLD_FIXTURE_ID}","log":{{"#));
    let mut expected = fixture_receipt();
    expected.id = OLD_FIXTURE_ID.into();
    expected.code.files.insert("src/a.rs".into(), "d1".into());

    let path = format!("validation/jin/unit/{OLD_FIXTURE_ID}.json");
    let receipt = receipt_from_bytes(Path::new(&path), text.as_bytes()).unwrap();
    assert_eq!(receipt.id, OLD_FIXTURE_ID);
    assert_eq!(receipt.time.other_load, None);
    assert_eq!(receipt.durations, None);
    assert_eq!(receipt_times(&receipt), Durations {
        wall: TimeAnswer::Measured(1.5), cpu: TimeAnswer::Measured(0.25), build: TimeAnswer::NotObserved,
    });
    assert!(receipt.flaky.is_empty());
    assert_eq!(receipt, expected);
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
        let path = format!("validation/jin/unit/{}.json", sealed.receipt.id);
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
fn a_matching_name_on_the_wrong_shape_is_a_bad_shape() {
    // The id of {"foo":1}: printf '{"foo":1}' | shasum -a 256, first 16 hex.
    let path = Path::new("validation/jin/unit/37a76343c8e3c695.json");
    let got = receipt_from_bytes(path, br#"{"id":"37a76343c8e3c695","foo":1}"#);
    assert!(matches!(&got, Err(ReceiptFileError::BadShape { path: named, .. }) if named == path), "{got:?}");
}

#[test]
fn a_receipt_text_is_parsed_once() {
    let sealed = seal_receipt(fixture_receipt());
    let before = RECEIPT_TEXT_PARSES.with(|parses| parses.get());
    receipt_from_bytes(Path::new(NAMED), sealed.text.as_bytes()).unwrap();
    assert_eq!(RECEIPT_TEXT_PARSES.with(|parses| parses.get()) - before, 1);
}
