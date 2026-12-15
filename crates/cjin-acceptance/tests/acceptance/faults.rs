// codechi:test rit
//! Fault streaks through the command: a test whose run leaves no record is retried, and the same fault on two
//! consecutive attempts is a finding until the test completes.
use super::*;

fn findings(repo: &Repo) -> String {
    fixture::run(&mut repo.cjin(&["show"]), 0)
}

#[test]
fn a_missing_record_is_retried_and_the_second_fault_is_a_finding() {
    let repo = Python.repo();
    Python.add(&repo, "a", "", "pass");
    Python.add(&repo, "b", "", "import os; os._exit(0)");
    Python.add(&repo, "c", "", "pass");
    repo.commit();
    let id = Python.id("b");
    for attempt in 1..=3 {
        let report = repo.full(4);
        assert_eq!(report["ran"], if attempt == 1 { 2 } else { 0 }, "{report}");
        assert_eq!(report["answered"], if attempt == 1 { 0 } else { 2 }, "{report}");
        assert_eq!(report["remaining"], 1, "{report}");
        let message = report["refusal"].as_str().unwrap();
        for part in [id.as_str(), "cannot read pytest scans", "Repeat the same command"] {
            assert!(message.contains(part), "{message}");
        }
        let shown = findings(&repo);
        assert_eq!(shown.matches("repeated fault").count(), usize::from(attempt >= 2), "{shown}");
        if attempt >= 2 {
            assert!(shown.contains("same fault on two consecutive attempts") && !shown.contains("Owner"), "{shown}");
        }
    }
    Python.add(&repo, "b", "", "pass");
    let fixed = repo.json(&["prove"], 0);
    assert_eq!(fixed["ran"], 1, "{fixed}");
    assert!(!findings(&repo).contains("repeated fault"));
    assert_eq!(repo.full(0)["ran"], 0);
}

