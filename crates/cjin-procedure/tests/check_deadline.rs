// codechi:test zit
mod stand_ins;

use cjin_report::CheckDeadline;
use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use stand_ins::{id, ran, Repo};
use std::sync::{Arc, atomic::AtomicU64};

fn save_pass(repo: &Repo, test: &str, rows: &[Row]) {
    repo.store.save_run(&SavedRun {
        test, key: "stored", rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
}

fn two_stored_tests() -> Repo {
    let mut repo = Repo::new();
    repo.outcomes.clear();
    for file in ["a/test_one.py", "a/test_three.py"] {
        let test = id(file);
        repo.outcomes.insert(test.clone(), "pass".into());
        save_pass(&repo, &test, &[Row::new(WT, file, "1")]);
    }
    repo.store.save_inventory("py:a", "listing", &[Row::new(WT, "a/src.py", "1")],
        &[id("a/test_one.py"), id("a/test_three.py")], &[]).unwrap();
    repo
}

#[test]
fn the_deadline_keeps_what_it_checked_and_runs_only_the_unchecked() {
    let plain = two_stored_tests();
    let (report, result) = plain.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.answered.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(),
        ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"], "{}", report.text());
    assert!(report.faults.is_empty(), "{}", report.text());
    assert_eq!(report.check_deadline, None);
    let plain_exit = report.exit;
    assert!(!plain.listed.lock().unwrap().contains(&"py:a".to_string()));

    let mut bounded = two_stored_tests();
    let clock = Arc::new(AtomicU64::new(0));
    bounded.clock_jump = Some(("a/test_one.py".into(), clock.clone()));
    let (report, result) = bounded.prove_on_clock(&clock);
    result.unwrap();
    assert_eq!(report.answered.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(),
        ["py:a/test_one.py::test_one"], "{}", report.text());
    assert_eq!(ran(&report), ["py:a/test_three.py::test_three"], "{}", report.text());
    assert_eq!(report.check_deadline, Some(CheckDeadline {
        store_size: 3, rows_checked: 2, node: "zone:a".into(), level: "zut".into(), seconds_in: 61.0,
    }));
    assert!(!bounded.listed.lock().unwrap().contains(&"py:a".to_string()));
    assert!(report.faults.is_empty(), "{}", report.text());
    assert_eq!(report.refusal, None, "{}", report.text());
    assert_eq!(report.exit, plain_exit, "{}", report.text());
}

#[test]
fn a_large_store_is_checked_within_the_deadline() {
    let mut repo = Repo::new();
    let tests: Vec<String> = (0..20_000).map(|n| format!("py:a/test_one.py::case_{n:06}")).collect();
    repo.outcomes = tests.iter().map(|test| (test.clone(), "pass".into())).collect();
    let rows = [Row::new(WT, "a/test_one.py", "1")];
    let runs: Vec<SavedRun<'_>> = tests.iter().map(|test| SavedRun {
        test, key: "stored", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).collect();
    repo.store.save_runs(&runs).unwrap();
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(report.answered.len(), 20_000, "{}", report.text());
    let answered: std::collections::BTreeSet<&str> = report.answered.iter().map(|(case, _)| case.id.as_str()).collect();
    assert_eq!(answered, tests.iter().map(String::as_str).collect());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.check_deadline, None);
    assert!(report.faults.is_empty(), "{}", report.text());
}
