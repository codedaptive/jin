use std::path::Path;

use serde_json::{json, Value};

use super::fixture_receipt::fixture_receipt;
use super::{receipt_from_bytes, seal_receipt, TimePart};

#[test]
fn its_json_keys_are_the_contract_names() {
    let part = TimePart {
        started_ms: 7,
        wall_seconds: 1.5,
        cpu_seconds: 0.25,
        build_seconds: Some(0.5),
        load: None,
        other_load: Some(0.5),
    };
    assert_eq!(
        serde_json::to_value(&part).unwrap(),
        json!({"started_ms": 7, "wall_seconds": 1.5, "cpu_seconds": 0.25, "build_seconds": 0.5, "load": null, "other_load": 0.5})
    );
}

#[test]
fn other_load_seals_and_reads_back() {
    let rows = [
        ("idle", Some(0.0), Some(json!(0.0))),
        ("shared", Some(0.62), Some(json!(0.62))),
        ("busy", Some(1.0), Some(json!(1.0))),
        ("not measured", None, Some(json!(null))),
    ];
    for (case, other_load, written) in rows {
        let mut receipt = fixture_receipt();
        receipt.time.other_load = other_load;
        let sealed = seal_receipt(receipt);
        let value: Value = serde_json::from_str(&sealed.text).unwrap();
        assert_eq!(value["time"].get("other_load"), written.as_ref(), "{case}");
        let path = format!("validation/jin/unit/{}.json", sealed.receipt.id);
        let back = receipt_from_bytes(Path::new(&path), sealed.text.as_bytes()).unwrap();
        assert_eq!(back.time.other_load, other_load, "{case}");
    }
}
