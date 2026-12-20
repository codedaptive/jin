// codechi:test rit
//! A trace Jin cannot read keeps the test's result and names the fault once (SPEC-jin 11.5, 5.9).
use super::*;

#[test]
fn a_trace_jin_cannot_read_keeps_the_result_and_names_the_fault() {
    let repo = Python.repo();
    Python.add(&repo, "a", "", "pass");
    Python.add(&repo, "b", "", "import os; os._exit(0)");
    Python.add(&repo, "c", "", "pass");
    repo.commit();
    let id = Python.id("b");
    let first = repo.full(1);
    report::counts(&first, 3);
    assert!(first["refusal"].is_null(), "{first}");
    assert_eq!(report::test(&first, &id)["outcome"], "error", "{first}");
    let named = first["findings"].as_array().unwrap().iter().filter_map(|f| f.as_str())
        .filter(|f| f.contains(id.as_str()) && f.contains("cannot read pytest scans")).count();
    assert_eq!(named, 1, "{first}");
    let again = repo.json(&["prove"], 1);
    assert_eq!(again["ran"], 0, "{again}");
    assert_eq!(again["answered"], 1, "{again}");
    assert_eq!(report::test(&again, &id)["answered"], true, "{again}");
    assert_eq!(report::test(&again, &id)["outcome"], "error", "{again}");
    Python.add(&repo, "b", "", "pass");
    let fixed = repo.json(&["prove"], 0);
    assert_eq!(fixed["ran"], 1, "{fixed}");
    assert_eq!(repo.full(0)["ran"], 3);
}
