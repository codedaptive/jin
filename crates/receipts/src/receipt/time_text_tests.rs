use serde_json::json;

use super::time_text::TimeText;

#[test]
fn its_json_writes_a_time_without_a_number_as_null() {
    let rows = [
        (
            "full",
            TimeText { started_ms: 7, wall_seconds: Some(Some(1.5)), cpu_seconds: Some(Some(0.25)), build_seconds: Some(Some(0.5)), load: Some(2.0), other_load: Some(0.25) },
            json!({"started_ms": 7, "wall_seconds": 1.5, "cpu_seconds": 0.25, "build_seconds": 0.5, "load": 2.0, "other_load": 0.25}),
        ),
        (
            "not measured",
            TimeText { started_ms: 7, wall_seconds: Some(None), cpu_seconds: Some(None), build_seconds: Some(None), load: None, other_load: None },
            json!({"started_ms": 7, "wall_seconds": null, "cpu_seconds": null, "build_seconds": null, "load": null, "other_load": null}),
        ),
        (
            "empty",
            TimeText { started_ms: 7, wall_seconds: None, cpu_seconds: None, build_seconds: None, load: None, other_load: None },
            json!({"started_ms": 7, "wall_seconds": null, "cpu_seconds": null, "build_seconds": null, "load": null, "other_load": null}),
        ),
    ];
    for (case, text, expected) in rows {
        assert_eq!(serde_json::to_value(&text).unwrap(), expected, "{case}");
    }
}

#[test]
fn its_json_reads_an_absent_key_apart_from_null() {
    type Row = (&'static str, serde_json::Value, [Option<Option<f64>>; 3]);
    let rows: [Row; 3] = [
        ("numbers", json!({"started_ms": 7, "wall_seconds": 1.5, "cpu_seconds": 0.25, "build_seconds": 0.5, "load": null}), [Some(Some(1.5)), Some(Some(0.25)), Some(Some(0.5))]),
        ("nulls", json!({"started_ms": 7, "wall_seconds": null, "cpu_seconds": null, "build_seconds": null, "load": null}), [Some(None), Some(None), Some(None)]),
        ("absent", json!({"started_ms": 7, "load": null}), [None, None, None]),
    ];
    for (case, value, expected) in rows {
        let text: TimeText = serde_json::from_value(value).unwrap();
        assert_eq!([text.wall_seconds, text.cpu_seconds, text.build_seconds], expected, "{case}");
    }
}

#[test]
fn other_load_reads_none_when_absent_or_null() {
    let rows = [
        ("absent", json!({"started_ms": 7, "load": null}), None),
        ("null", json!({"started_ms": 7, "load": null, "other_load": null}), None),
        ("a share", json!({"started_ms": 7, "load": null, "other_load": 0.62}), Some(0.62)),
    ];
    for (case, value, expected) in rows {
        let text: TimeText = serde_json::from_value(value).unwrap();
        assert_eq!(text.other_load, expected, "{case}");
    }
}
