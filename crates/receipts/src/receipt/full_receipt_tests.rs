use serde_json::{json, Value};

use super::fixture_receipt::{fixture_receipt, FIXTURE_TEXT};
use super::{FullReceipt, Number, Repeated, ReproducesPart};

fn full(numbers: Vec<Number>, reproduces: Option<ReproducesPart>, replaces: Vec<String>) -> FullReceipt {
    FullReceipt { receipt: fixture_receipt(), numbers, reproduces, replaces }
}

#[test]
fn its_json_is_the_receipt_with_the_added_parts_beside_its_keys() {
    let latency = Number { name: "latency".into(), value: 12.5, unit: "ms".into() };
    let repeats = Repeated::Receipt("0123456789abcdef".into());
    let reproduces = ReproducesPart { repeats, tolerance: 0.1, agreed: true };
    let fixture: Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    let rows = [
        ("no added parts", full(vec![], None, vec![]), None, None, None),
        (
            "numbers and reproduces",
            full(vec![latency], Some(reproduces), vec![]),
            Some(json!([{"name": "latency", "unit": "ms", "value": 12.5}])),
            Some(json!({"agreed": true, "repeats": {"receipt": "0123456789abcdef"}, "tolerance": 0.1})),
            None,
        ),
        (
            "replaces",
            full(vec![], None, vec!["0123456789abcdef".into(), "fedcba9876543210".into()]),
            None,
            None,
            Some(json!(["0123456789abcdef", "fedcba9876543210"])),
        ),
    ];
    for (case, full, numbers, reproduces, replaces) in rows {
        let mut value = serde_json::to_value(&full).unwrap();
        let object = value.as_object_mut().unwrap();
        assert_eq!(object.remove("id"), Some(json!("")), "{case}");
        assert_eq!(object.remove("numbers"), numbers, "{case}");
        assert_eq!(object.remove("reproduces"), reproduces, "{case}");
        assert_eq!(object.remove("replaces"), replaces, "{case}");
        assert_eq!(value, fixture, "{case}");
        let back: FullReceipt = serde_json::from_value(serde_json::to_value(&full).unwrap()).unwrap();
        assert_eq!(back, full, "{case}");
    }
}
