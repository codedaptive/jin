use std::path::Path;

use crate::build::signature_valid;

use super::fixture_receipt::fixture_receipt;
use super::{full_receipt_from_bytes, id_matches_text, seal_full_receipt_built, DurationWord, Durations, FullReceipt, NotFinite, Number};

/// The id and signature of the fixture sealed by build `b1` (`seal_receipt_built_tests`), worked out in the shell.
const BUILT_ID: &str = "78d7482ae82b50fa";
const BUILT_SIGNATURE: &str = "120f14b476f6c7786e317307bf3fd9210b43ef663855aa9092826ebb9f153892";
/// The first 16 hex of `shasum -a 256` of that text with `"numbers":[{"name":"latency","unit":"ms","value":12.5}],`
/// put after `"machine":"m1",`, and the HMAC under `build_key("b1")` over that id, worked out the same way.
const NUMBERS_ID: &str = "52bb8fefb7dcb1c9";
const NUMBERS_SIGNATURE: &str = "bac5a5dadf8398f9645673dff0e2bec730a75891f20d29875ca9bc1b6564d9b1";

fn latency(value: f64) -> Number {
    Number { name: "latency".into(), value, unit: "ms".into() }
}

fn full(numbers: Vec<Number>) -> FullReceipt {
    FullReceipt {
        receipt: fixture_receipt(),
        numbers,
        reproduces: None,
        replaces: vec![],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    }
}

#[test]
fn seal_full_receipt_built_ids_the_full_text_and_signs_the_id() {
    let plain = seal_full_receipt_built(full(vec![]), "b1").unwrap();
    assert_eq!(plain.receipt.id, BUILT_ID, "no added parts: the receipt's own id");
    assert_eq!(plain.receipt.signature.as_deref(), Some(BUILT_SIGNATURE), "no added parts");

    let sealed = seal_full_receipt_built(full(vec![latency(12.5)]), "b1").unwrap();
    assert_eq!(sealed.receipt.id, NUMBERS_ID, "the numbers are in the id");
    assert_eq!(sealed.receipt.signature.as_deref(), Some(NUMBERS_SIGNATURE), "the signature is over that id");
    assert_eq!(sealed.receipt.build.as_deref(), Some("b1"));
    assert!(signature_valid(&sealed.receipt));
    for part in ["\n  \"build\": \"b1\",\n", "\n  \"signature\": \"", "\n  \"numbers\": [\n"] {
        assert!(sealed.text.contains(part), "{part} in {}", sealed.text);
    }
    let file = format!("{}.json", sealed.receipt.id);
    let back = full_receipt_from_bytes(Path::new(&file), sealed.text.as_bytes()).unwrap();
    assert_eq!(back.numbers, [latency(12.5)]);
    assert_eq!(back.receipt, sealed.receipt);

    let mut words = full(vec![latency(12.5)]);
    words.receipt.time.wall_seconds = 9.0;
    words.receipt.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    let sealed = seal_full_receipt_built(words, "b1").unwrap();
    assert_eq!(sealed.receipt.time.wall_seconds, 0.0);
    assert!(id_matches_text(&serde_json::from_str(&sealed.text).unwrap()));
    assert!(signature_valid(&sealed.receipt));
    let file = format!("{}.json", sealed.receipt.id);
    let back = full_receipt_from_bytes(Path::new(&file), sealed.text.as_bytes()).unwrap();
    assert_eq!(back.receipt, sealed.receipt);
    assert_eq!(back.numbers, [latency(12.5)]);

    // Counted 3 passed and the fixture's 1 failed and 2 skipped; a not-counted text leaves them out and reads back
    // zeros.
    let mut uncounted = FullReceipt { not_counted: true, ..full(vec![]) };
    uncounted.receipt.tests.passed = 3;
    let sealed = seal_full_receipt_built(uncounted, "b1").unwrap();
    assert_eq!((sealed.receipt.tests.passed, sealed.receipt.tests.failed, sealed.receipt.tests.skipped), (0, 0, 0));
    assert!(signature_valid(&sealed.receipt));
    let file = format!("{}.json", sealed.receipt.id);
    let back = full_receipt_from_bytes(Path::new(&file), sealed.text.as_bytes()).unwrap();
    assert_eq!(back.receipt, sealed.receipt);
    assert!(back.not_counted);

    let refused = seal_full_receipt_built(full(vec![latency(f64::NAN)]), "b1");
    assert_eq!(refused, Err(NotFinite { name: "latency".into() }));
}
