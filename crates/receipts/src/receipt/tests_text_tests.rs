use serde_json::{json, Value};

use super::tests_text::TestsText;

fn read(extra: Value) -> TestsText {
    let mut value = json!({"failures": [], "list": "0011", "earlier_list": null, "missing": []});
    value.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    serde_json::from_value(value).unwrap()
}

#[test]
fn its_counts_and_flag_read_absent_null_and_a_value_apart() {
    let rows = [
        ("absent", json!({}), (None, None, None, None)),
        (
            "null",
            json!({"passed": null, "failed": null, "skipped": null, "not_counted": null}),
            (Some(None), Some(None), Some(None), Some(None)),
        ),
        (
            "values",
            json!({"passed": 3, "failed": 1, "skipped": 2, "not_counted": true}),
            (Some(Some(3)), Some(Some(1)), Some(Some(2)), Some(Some(true))),
        ),
    ];
    for (case, extra, expected) in rows {
        let text = read(extra);
        assert_eq!((text.passed, text.failed, text.skipped, text.not_counted), expected, "{case}");
    }
}

#[test]
fn absent_counts_and_flag_are_left_out_of_its_text() {
    let expected = json!({"failures": [], "list": "0011", "earlier_list": null, "missing": []});
    assert_eq!(serde_json::to_value(read(json!({}))).unwrap(), expected);
}
