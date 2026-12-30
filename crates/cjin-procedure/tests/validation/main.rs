// codechi:test validation
#[path = "../stand_ins/mod.rs"]
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, SavedRun};
use stand_ins::Repo;

#[test]
fn a_large_store_is_checked_within_the_deadline() {
    let mut repo = Repo::new();
    let tests: Vec<String> = (0..20_000).map(|n| format!("py:a/test_one.py::case_{n:06}")).collect();
    repo.outcomes = tests.iter().map(|test| (test.clone(), "pass".into())).collect();
    let rows: Vec<Vec<Row>> = (0..20_000).map(|n| {
        let file = format!("a/input_{:04}.py", n % 2_000);
        repo.states.insert(file.clone(), "1".into());
        repo.base.insert(file.clone(), "1".into());
        vec![Row::new(WT, file, "1")]
    }).collect();
    let runs: Vec<SavedRun<'_>> = tests.iter().zip(&rows).map(|(test, rows)| SavedRun {
        test, key: "stored", rows, duration_ms: Some(1), platform: "test", outcome: "pass", reason: None,
        output: "", caller: "prove", group: None,
    }).collect();
    repo.store.save_runs(&runs, &[]).unwrap();
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(report.answered.len(), 20_000, "{}", report.text());
    let answered: std::collections::BTreeSet<&str> = report.answered.iter().map(|(case, _)| case.id.as_str()).collect();
    assert_eq!(answered, tests.iter().map(String::as_str).collect());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.check_deadline, None);
    assert!(report.faults.is_empty(), "{}", report.text());
}
