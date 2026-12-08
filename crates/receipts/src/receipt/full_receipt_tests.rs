use serde_json::{json, Value};

use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::{FullReceipt, Number, Receipt, Repeated, ReproducesPart};

fn full(numbers: Vec<Number>, reproduces: Option<ReproducesPart>, replaces: Vec<String>) -> FullReceipt {
    FullReceipt { receipt: fixture_receipt(), numbers, reproduces, replaces, skipped_tests: vec![] }
}

// The round trip of both hand impls (`serialize_full_receipt`, `deserialize_full_receipt`) lives here, beside the
// type: what one writes the other reads, so they are proven together.
#[test]
fn its_json_is_the_receipt_with_the_added_parts_beside_its_keys() {
    let latency = Number { name: "latency".into(), value: 12.5, unit: "ms".into() };
    let repeats = Repeated::Receipt("0123456789abcdef".into());
    let reproduces = ReproducesPart { repeats, tolerance: 0.1, agreed: true };
    let fixture: Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    let skipped = vec!["t::slow".to_owned(), "t::flaky".to_owned()];
    let rows = [
        ("no added parts", full(vec![], None, vec![]), None, None, None, None),
        (
            "numbers and reproduces",
            full(vec![latency], Some(reproduces), vec![]),
            Some(json!([{"name": "latency", "unit": "ms", "value": 12.5}])),
            Some(json!({"agreed": true, "repeats": {"receipt": "0123456789abcdef"}, "tolerance": 0.1})),
            None,
            None,
        ),
        (
            "replaces",
            full(vec![], None, vec!["0123456789abcdef".into(), "fedcba9876543210".into()]),
            None,
            None,
            Some(json!(["0123456789abcdef", "fedcba9876543210"])),
            None,
        ),
        (
            "skipped names, inside tests",
            FullReceipt { skipped_tests: skipped, ..full(vec![], None, vec![]) },
            None,
            None,
            None,
            Some(json!(["t::slow", "t::flaky"])),
        ),
    ];
    for (case, full, numbers, reproduces, replaces, skipped_names) in rows {
        let mut value = serde_json::to_value(&full).unwrap();
        let object = value.as_object_mut().unwrap();
        assert_eq!(object.remove("id"), Some(json!("")), "{case}");
        assert_eq!(object.remove("numbers"), numbers, "{case}");
        assert_eq!(object.remove("reproduces"), reproduces, "{case}");
        assert_eq!(object.remove("replaces"), replaces, "{case}");
        let tests = object.get_mut("tests").unwrap().as_object_mut().unwrap();
        assert_eq!(tests.remove("skipped_names"), skipped_names, "{case}");
        assert_eq!(value, fixture, "{case}");
        let back: FullReceipt = serde_json::from_value(serde_json::to_value(&full).unwrap()).unwrap();
        assert_eq!(back, full, "{case}");
    }
}

#[test]
fn skipped_names_that_are_not_an_array_of_strings_are_refused() {
    let rows = [
        ("a string", json!("t::slow")),
        ("a number in the array", json!(["t::slow", 3])),
        ("null", json!(null)),
    ];
    for (case, names) in rows {
        let mut value = serde_json::to_value(full(vec![], None, vec![])).unwrap();
        value["tests"]["skipped_names"] = names;
        assert!(serde_json::from_value::<FullReceipt>(value).is_err(), "{case}");
    }
}

#[test]
fn its_default_is_the_default_receipt_with_no_added_parts() {
    let expected = FullReceipt {
        receipt: Receipt::default(),
        numbers: vec![],
        reproduces: None,
        replaces: vec![],
        skipped_tests: vec![],
    };
    assert_eq!(FullReceipt::default(), expected);
}
