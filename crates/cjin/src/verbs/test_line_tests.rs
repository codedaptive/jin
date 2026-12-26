// codechi:test zut
use super::test_line::test_line;
use serde_json::json;

#[test]
fn test_line_appends_a_recorded_reason() {
    for (test, expected) in [
        (json!({"file": "z/a.py", "outcome": "fail", "test": "py:z/a.py::t", "reason": "timed out"}),
            "z/a.py fail py:z/a.py::t (timed out)\n"),
        (json!({"file": "z/a.py", "outcome": "skipped", "test": "py:z/a.py::t", "reason": null}),
            "z/a.py skipped py:z/a.py::t\n"),
    ] {
        assert_eq!(test_line(&test), expected);
    }
}
