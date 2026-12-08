use serde_json::{json, Value};

use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::{FullReceipt, Number, Receipt, Repeated, ReproducesPart, TestsPart};

fn full(numbers: Vec<Number>, reproduces: Option<ReproducesPart>, replaces: Vec<String>) -> FullReceipt {
    FullReceipt {
        receipt: fixture_receipt(),
        numbers,
        reproduces,
        replaces,
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    }
}

// The round trip of both hand impls (`serialize_full_receipt`, `deserialize_full_receipt`) lives here, beside the
// type: what one writes the other reads, so they are proven together.
#[test]
fn its_json_is_the_receipt_with_the_added_parts_beside_its_keys() {
    let latency = Number { name: "latency".into(), value: 12.5, unit: "ms".into() };
    let repeats = Repeated::Receipt("0123456789abcdef".into());
    let reproduces = ReproducesPart { repeats, tolerance: 0.1, agreed: true };
    let mut fixture: Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    let fixture_tests = fixture["tests"].as_object_mut().unwrap();
    let fixture_counts = ["passed", "failed", "skipped"].map(|count| fixture_tests.remove(count));
    assert_eq!(fixture_counts, [Some(json!(0)), Some(json!(1)), Some(json!(2))]);
    // Read back, tests that are not counted have zeros for counts, so the row's receipt has them already.
    let uncounted = Receipt { tests: TestsPart { failed: 0, skipped: 0, ..fixture_receipt().tests }, ..fixture_receipt() };
    let skipped = vec!["t::slow".to_owned(), "t::flaky".to_owned()];
    let rows = [
        ("no added parts", full(vec![], None, vec![]), None, None, None, None, None),
        (
            "numbers and reproduces",
            full(vec![latency], Some(reproduces), vec![]),
            Some(json!([{"name": "latency", "unit": "ms", "value": 12.5}])),
            Some(json!({"agreed": true, "repeats": {"receipt": "0123456789abcdef"}, "tolerance": 0.1})),
            None,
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
            None,
        ),
        (
            "skipped names, inside tests",
            FullReceipt { skipped_tests: skipped, ..full(vec![], None, vec![]) },
            None,
            None,
            None,
            Some(json!(["t::slow", "t::flaky"])),
            None,
        ),
        (
            "not counted, inside tests",
            FullReceipt { receipt: uncounted, not_counted: true, ..full(vec![], None, vec![]) },
            None,
            None,
            None,
            None,
            Some(json!(true)),
        ),
    ];
    for (case, full, numbers, reproduces, replaces, skipped_names, not_counted) in rows {
        let mut value = serde_json::to_value(&full).unwrap();
        let object = value.as_object_mut().unwrap();
        assert_eq!(object.remove("id"), Some(json!("")), "{case}");
        assert_eq!(object.remove("numbers"), numbers, "{case}");
        assert_eq!(object.remove("reproduces"), reproduces, "{case}");
        assert_eq!(object.remove("replaces"), replaces, "{case}");
        let tests = object.get_mut("tests").unwrap().as_object_mut().unwrap();
        assert_eq!(tests.remove("skipped_names"), skipped_names, "{case}");
        let counts = ["passed", "failed", "skipped"].map(|count| tests.remove(count));
        let expected_counts = match not_counted {
            Some(_) => [None, None, None],
            None => [Some(json!(0)), Some(json!(1)), Some(json!(2))],
        };
        assert_eq!(counts, expected_counts, "{case}");
        assert_eq!(tests.remove("not_counted"), not_counted, "{case}");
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
fn a_not_counted_that_is_not_a_bool_is_refused() {
    let rows = [("a string", json!("yes")), ("a number", json!(1)), ("null", json!(null))];
    for (case, flag) in rows {
        let mut value = serde_json::to_value(full(vec![], None, vec![])).unwrap();
        value["tests"]["not_counted"] = flag;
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
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    };
    assert_eq!(FullReceipt::default(), expected);
}
