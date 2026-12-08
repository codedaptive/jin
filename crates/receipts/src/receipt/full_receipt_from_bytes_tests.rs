use std::path::Path;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use serde_json::{json, Value};

use super::{
    full_receipt_from_bytes, id_of_text, receipt_from_bytes, seal_full_receipt, seal_receipt, value_text_without_id,
    FailingTest, FullReceipt, Number, DurationWord, Durations, Receipt, ReceiptFileError, Repeated, ReproducesPart,
    RECEIPT_TEXT_PARSES,
};

fn number(name: &str, value: f64) -> Number {
    Number { name: name.into(), value, unit: "s".into() }
}

/// The file name, text and read-back value of `full` once sealed.
fn sealed(full: FullReceipt) -> (String, String, FullReceipt) {
    let sealed = seal_full_receipt(full.clone()).unwrap();
    let mut expected = full;
    expected.receipt.id = sealed.receipt.id.clone();
    (format!("validation/jin/unit/{}.json", sealed.receipt.id), sealed.text, expected)
}

#[test]
fn sealed_full_and_milestone_one_receipts_read_back() {
    let with = |numbers, reproduces| FullReceipt {
        receipt: fixture_receipt(),
        numbers,
        reproduces,
        replaces: vec![],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    };
    let mut fixture = fixture_receipt();
    fixture.id = FIXTURE_ID.into();
    let reproduces = ReproducesPart { repeats: Repeated::Claim(number("rss", 300.0)), tolerance: 0.1, agreed: false };
    let replaces = vec!["0123456789abcdef".to_owned(), "fedcba9876543210".to_owned()];
    let mut with_words = fixture_receipt();
    with_words.time.wall_seconds = 0.0;
    with_words.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    // Sealed with counts (passed 3, and the fixture's failed 1, skipped 2); the sealed receipt and its read-back both
    // hold zeros.
    let mut uncounted = FullReceipt { not_counted: true, ..with(vec![], None) };
    uncounted.receipt.tests.passed = 3;
    let uncounted_sealed = seal_full_receipt(uncounted.clone()).unwrap();
    let mut zeroed = uncounted;
    zeroed.receipt.id = uncounted_sealed.receipt.id.clone();
    (zeroed.receipt.tests.passed, zeroed.receipt.tests.failed, zeroed.receipt.tests.skipped) = (0, 0, 0);
    assert_eq!(uncounted_sealed.receipt, zeroed.receipt, "not counted: sealing zeroes the counts");
    let uncounted_path = format!("validation/jin/unit/{}.json", zeroed.receipt.id);
    let rows = [
        ("duration words", sealed(FullReceipt { receipt: with_words, ..with(vec![], None) })),
        ("full", sealed(with(vec![number("latency", 12.5)], Some(reproduces)))),
        ("replaces", sealed(FullReceipt { replaces: replaces.clone(), ..with(vec![], None) })),
        ("settles", sealed(FullReceipt { settles: vec![replaces[0].clone()], replaces,..with(vec![], None) })),
        ("skipped names", sealed(FullReceipt { skipped_tests: vec!["t::slow".into()], ..with(vec![], None) })),
        ("not counted", (uncounted_path, uncounted_sealed.text, zeroed)),
        ("flaky", sealed(FullReceipt {
            receipt: Receipt {
                flaky: vec![FailingTest {
                    name: "t::flaky".into(), place: "src/a.rs:7".into(), message: "first failure".into(),
                }],
                ..fixture_receipt()
            },
            ..with(vec![], None)
        })),
        (
            "milestone 1",
            (
                format!("validation/jin/unit/{FIXTURE_ID}.json"),
                seal_receipt(fixture_receipt()).text,
                FullReceipt { receipt: fixture, ..with(vec![], None) },
            ),
        ),
        // f64 equality is bit equality for these finite, non-zero values.
        ("0.1", sealed(with(vec![number("x", 0.1)], None))),
        ("0.30000000000000004", sealed(with(vec![number("x", 0.30000000000000004)], None))),
        ("1e-300", sealed(with(vec![number("x", 1e-300)], None))),
    ];
    for (case, (path, text, expected)) in rows {
        if case == "duration words" {
            let value: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(value["durations"], serde_json::json!({"wall":"pending","cpu":"measured","build":"not_observed"}));
            assert_eq!(value["time"].get("wall_seconds"), Some(&serde_json::Value::Null), "{case}");
        }
        // The milestone-1 view reads every one of them too, ignoring the parts it does not hold.
        let receipt = expected.receipt.clone();
        assert_eq!(receipt_from_bytes(Path::new(&path), text.as_bytes()), Ok(receipt), "{case}");
        assert_eq!(full_receipt_from_bytes(Path::new(&path), text.as_bytes()), Ok(expected), "{case}");
    }
}

#[test]
fn counts_that_disagree_with_not_counted_are_a_bad_shape() {
    let not_counted = seal_full_receipt(FullReceipt { receipt: fixture_receipt(), not_counted: true, ..Default::default() });
    let counted = seal_receipt(fixture_receipt());
    let rows = [
        ("not counted, with passed", not_counted.unwrap().text, ("passed", Some(json!(0))), "tests.passed is there and tests.not_counted is true"),
        ("counted, without passed", counted.text, ("passed", None), "tests.passed is missing and tests are counted"),
    ];
    for (case, text, (key, count), message) in rows {
        // Only the count is changed and the id made again over the new text, so the name check passes.
        let mut value: Value = serde_json::from_str(&text).unwrap();
        let tests = value["tests"].as_object_mut().unwrap();
        match count {
            Some(count) => tests.insert(key.to_owned(), count),
            None => tests.remove(key),
        };
        let id = id_of_text(&value_text_without_id(&value));
        value["id"] = json!(id);
        let path = format!("validation/jin/unit/{id}.json");
        let bytes = value.to_string();
        let bad_shape = |read: Result<(), ReceiptFileError>| match read {
            Err(ReceiptFileError::BadShape { path: named, detail }) => named == Path::new(&path) && detail.contains(message),
            _ => false,
        };
        assert!(bad_shape(receipt_from_bytes(Path::new(&path), bytes.as_bytes()).map(drop)), "{case}: plain");
        assert!(bad_shape(full_receipt_from_bytes(Path::new(&path), bytes.as_bytes()).map(drop)), "{case}: full");
    }
}

#[test]
fn a_full_receipt_text_is_parsed_once() {
    let (path, text, _) = sealed(FullReceipt { receipt: fixture_receipt(), ..Default::default() });
    let before = RECEIPT_TEXT_PARSES.with(|parses| parses.get());
    full_receipt_from_bytes(Path::new(&path), text.as_bytes()).unwrap();
    assert_eq!(RECEIPT_TEXT_PARSES.with(|parses| parses.get()) - before, 1);
}

#[test]
fn a_full_receipt_text_that_repeats_replaces_is_a_bad_shape() {
    let replaces = vec!["0123456789abcdef".to_owned()];
    let (path, text, expected) = sealed(FullReceipt { receipt: fixture_receipt(), replaces, ..Default::default() });
    let edited = text.replacen('{', r#"{"replaces": [],"#, 1);
    assert_ne!(edited, text, "the repeat is inserted");
    assert_eq!(full_receipt_from_bytes(Path::new(&path), text.as_bytes()), Ok(expected), "unedited");
    match full_receipt_from_bytes(Path::new(&path), edited.as_bytes()) {
        Err(ReceiptFileError::BadShape { path: named, detail }) => {
            assert_eq!(named, Path::new(&path));
            assert!(detail.contains("`replaces`"), "{detail}");
        }
        got => panic!("repeated replaces: {got:?}"),
    }
}
