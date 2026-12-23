// codechi:test zit
mod stand_ins;

use cjin_store::{Observations, Receipts};
use stand_ins::{id, Repo};

macro_rules! failed_save_rows {
    ($($name:ident: ($outcome:expr, $expected_exit:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
            repo.outcomes.insert(id("a/test_one.py"), $outcome.into());
            repo.unusable_at = Some(("save_runs", "database unavailable".into()));
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            if $expected_exit == 1 {
                assert!(result.is_ok(), "{result:?}; {}", report.text());
                assert_eq!(report.exit, 1, "{}", report.text());
                assert!(report.findings.iter().any(|line| line == "store not ready, results not kept: database unavailable"), "{}", report.text());
                assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
            } else {
                assert_eq!(result.err().as_deref(), Some("4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{}", report.text());
            }
            assert_eq!(report.ran.len(), 1, "{}", report.text());
            assert!(repo.store.observations_of(&[id("a/test_one.py")]).unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

failed_save_rows! {
    failed_save_after_pass_stops: ("pass", 4),
    failed_save_after_failure_exits_one: ("fail", 1),
}

macro_rules! second_save_rows {
    ($($name:ident: ($outcome:expr, $expected_exit:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.edit("a/test_zz.py", "1");
            repo.base.insert("a/test_zz.py".into(), "1".into());
            repo.declared.push(("a/test_zz.py".into(), "zut".into()));
            repo.outcomes.insert(id("a/test_zz.py"), "pass".into());
            repo.reaches.get_mut("a/src.py").unwrap().extend(["a/test_three.py".into(), "a/test_zz.py".into()]);
            repo.outcomes.insert(id("a/test_one.py"), $outcome.into());
            repo.jobs = 1;
            repo.reads_window.calls_before_failure.store(1, std::sync::atomic::Ordering::SeqCst);
            repo.unusable_at = Some(("save_runs", "database unavailable".into()));
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            if $expected_exit == 1 {
                assert!(result.is_ok(), "{result:?}; {}", report.text());
                assert_eq!(report.exit, 1, "{}", report.text());
                assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
                assert!(report.findings.iter().any(|line| line == "store not ready, results not kept: database unavailable"), "{}", report.text());
            } else {
                assert_eq!(result.err().as_deref(), Some("4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{}", report.text());
            }
            assert_eq!(report.ran.len(), 2, "{}", report.text());
            assert_eq!(report.ran[0].case.id, id("a/test_one.py"), "{}", report.text());
            assert_eq!(report.ran[0].outcome, $outcome, "{}", report.text());
            assert!(!repo.store.observations_of(&[id("a/test_one.py")]).unwrap().is_empty());
            assert!(repo.store.observations_of(&[id("a/test_three.py")]).unwrap().is_empty());
            assert!(report.remaining > 0, "{}", report.text());
            assert!(report.pending.iter().any(|(case, _)| case.id == id("a/test_zz.py")), "{}", report.text());
            assert!(!report.ran.iter().any(|run| run.case.id == id("a/test_zz.py")), "{}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

second_save_rows! {
    second_save_after_pass_stops: ("pass", 4),
    second_save_after_failure_exits_one: ("fail", 1),
}

#[test]
fn bound_stop_precedes_a_failed_save() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    let stop_line = cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1));
    repo.errors.insert(id("a/test_three.py"), cjin_runner::RunError::Bounded { message: stop_line.clone(), kept: Vec::new() });
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "save was not attempted: {}", report.text());
    assert!(result.is_err(), "{result:?}; {}", report.text());
    let error = result.unwrap_err();
    assert_eq!(error, format!("4:{stop_line} What finished is not kept.\nstore not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
}

#[test]
fn told_stop_precedes_a_failed_save() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    repo.errors.insert(id("a/test_three.py"), cjin_runner::RunError::Fatal(cjin_runner::told_to_stop("test_three")));
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "save was not attempted: {}", report.text());
    let error = result.unwrap_err();
    assert_eq!(error, "4:test_three was stopped, with every process it started, when Jin was told to stop; it runs again on the next call. What finished is not kept.\nstore not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    assert!(!cjin_runner::ended_by_stop(&error), "{error}");
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn failed_receipt_save_blocks_the_level_above() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("save_receipt_with_config", "database unavailable".into()));
    let (report, result) = repo.prove("zit", Some("a"), false, false);
    assert_eq!(result.err().as_deref(), Some("4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{}", report.text());
    assert_eq!(report.not_run, ["zone:a zit: not run; zut has no receipt in zone:a: store not ready, results not kept: database unavailable."], "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn failure_before_bound_keeps_the_failed_save_fault() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    let stop = cjin_runner::stopped_at_bound("test_three", std::time::Duration::from_secs(1));
    repo.errors.insert(id("a/test_three.py"), cjin_runner::RunError::Fatal(stop.clone()));
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains(&stop)), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"));
    assert!(report.findings.iter().any(|line| line == "store not ready, results not kept: database unavailable"));
}

#[test]
fn full_because_runs_nothing_with_an_unusable_store() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable = Some("database unavailable".into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(result.err().as_deref(), Some("4:store not ready, nothing run: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}
