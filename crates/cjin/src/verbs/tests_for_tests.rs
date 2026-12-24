// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use crate::store_call::StoreCall;
use serde_json::json;

#[test]
fn lookup_in_sets_up_rows_only_for_requested_files() {
    let temp = tempfile::tempdir().unwrap();
    let file = "src/example.rs".to_string();
    for (case, files, expected) in [
        ("one file", vec![&file], Err(unresolved_fault())),
        ("no files", vec![], Ok((vec![], 0))),
    ] {
        let call = StoreCall::saying(|_| panic!());
        assert_eq!(super::lookup_in(unresolved(temp.path()), &files, None, &call), expected, "{case}");
    }
}

#[test]
fn tests_json_names_the_store_set_aside_or_null() {
    let test = json!({"test": "py:test_a.py::test_a", "file": "src/a.py", "outcome": "pass"});
    for (case, set_aside, expected) in [
        (
            "set aside",
            Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into())),
            json!({
                "version": 1,
                "tests": [{"test": "py:test_a.py::test_a", "file": "src/a.py", "outcome": "pass"}],
                "set_aside": {"old": "/r/.cjin/store.db", "new": "/r/.cjin/store-2.db"},
            }),
        ),
        (
            "none",
            None,
            json!({
                "version": 1,
                "tests": [{"test": "py:test_a.py::test_a", "file": "src/a.py", "outcome": "pass"}],
                "set_aside": null,
            }),
        ),
    ] {
        assert_eq!(super::tests_json(std::slice::from_ref(&test), set_aside), expected, "{case}");
    }
}
