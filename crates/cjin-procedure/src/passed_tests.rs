use crate::passed::passed;
use cjin_store::Observation;

#[test]
fn passed_counts_only_results_that_all_passed() {
    let mut failures = Vec::new();
    for (label, outcomes, expected) in [
        ("all pass", Some(vec!["pass", "pass"]), true),
        ("dispute", Some(vec!["pass", "fail"]), false),
        ("failure", Some(vec!["fail"]), false),
        ("error", Some(vec!["error"]), false),
        ("pass and skip", Some(vec!["pass", "skipped"]), true),
        ("only a skip", Some(vec!["skipped"]), false),
        ("no observations", None, false),
    ] {
        let seen: Option<Vec<Observation>> = outcomes.map(|outcomes| outcomes.into_iter().enumerate()
            .map(|(i, outcome)| Observation { id: i.to_string(), outcome: outcome.into() }).collect());
        let actual = passed(seen.as_ref(), &|_| Ok(None));
        if actual != Ok(expected) {
            failures.push((label, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
