// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use crate::store_call::StoreCall;
use serde_json::json;

#[test]
fn lookup_in_sets_up_rows_only_for_requested_files() {
    let temp = tempfile::tempdir().unwrap();
    let file = "src/example.rs".to_string();
    for (case, files, expected) in [
        ("one file", vec![&file], Err(cjin_runner::RunFault::Failed(unresolved_fault()))),
        ("no files", vec![], Ok((vec![], 0))),
    ] {
        let call = StoreCall::saying(|_| panic!());
        assert_eq!(super::lookup_in(unresolved(temp.path()), &files, None, &call), expected, "{case}");
    }
}

#[test]
fn placements_counts_each_test_without_a_role_once() {
    use cjin_store::History;
    let db = store_memory::Memory::default();
    let (configs, runners) = super::super::stored_placement_tests::placed_pytest();
    let a = "py:a/test_a.py::test_a";
    let b = "py:a/test_a.py::test_b";
    let tests = [a, b, a];
    db.save_feedback("listing", &["old".into()], "py:a\tcode\t\t{\"a/test_a.py\":\"TestFile\"}\tfree").unwrap();
    db.save_feedback("listing", &["new".into()], "py:a\tcode\tfailed").unwrap();
    assert_eq!(super::placements(&db, &configs, &runners, tests.into_iter()), Ok((Default::default(), 2)));
}

#[test]
fn tests_json_names_set_aside_null() {
    let test = json!({"test": "py:test_a.py::test_a", "file": "src/a.py", "outcome": "pass"});
    assert_eq!(
        super::tests_json(std::slice::from_ref(&test)),
        json!({
            "version": 1,
            "tests": [{"test": "py:test_a.py::test_a", "file": "src/a.py", "outcome": "pass"}],
            "set_aside": null,
        })
    );
}
