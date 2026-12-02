use std::path::Path;

use super::fixture_receipt::{fixture_receipt, FIXTURE_ID};
use super::{
    full_receipt_from_bytes, receipt_from_bytes, seal_full_receipt, seal_receipt, FailingTest, FullReceipt, Number,
    DurationWord, Durations, Receipt, Repeated, ReproducesPart,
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
        skipped_tests: vec![],
    };
    let mut fixture = fixture_receipt();
    fixture.id = FIXTURE_ID.into();
    let reproduces = ReproducesPart { repeats: Repeated::Claim(number("rss", 300.0)), tolerance: 0.1, agreed: false };
    let replaces = vec!["0123456789abcdef".to_owned(), "fedcba9876543210".to_owned()];
    let mut with_words = fixture_receipt();
    with_words.time.wall_seconds = 0.0;
    with_words.durations = Some(Durations { wall: DurationWord::Pending, cpu: DurationWord::Measured, build: DurationWord::NotObserved });
    let rows = [
        ("duration words", sealed(FullReceipt { receipt: with_words, ..with(vec![], None) })),
        ("full", sealed(with(vec![number("latency", 12.5)], Some(reproduces)))),
        ("replaces", sealed(FullReceipt { replaces, ..with(vec![], None) })),
        ("skipped names", sealed(FullReceipt { skipped_tests: vec!["t::slow".into()], ..with(vec![], None) })),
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
