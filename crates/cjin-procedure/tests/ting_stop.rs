// codechi:test zit
mod stand_ins;

use cjin_store::{Receipts, RegistrationIndex};
use cjin_ting::{NotReady, TingError};
use stand_ins::{id, ran, Repo};
use stand_ins::Question::{Fresh, Reach};

macro_rules! stop_case {
    ($name:ident, $plan:expr, $question:expr, $error:expr, $reason:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some(($question, TingError::NotReady($error)));
            let (report, result) = repo.prove("zut", Some("a"), $plan, false);
            assert!(report.ran.is_empty(), "{}", report.text());
            assert!(report.saved.is_empty(), "{}", report.text());
            assert!(repo.runs_seen.lock().unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
            assert!(repo.store.registrations_of(&[id("a/test_one.py")]).unwrap().latest_key.is_empty());
            let error = result.expect_err("unready Ting must stop");
            assert_eq!(error, format!("4:Ting not ready, nothing run: {}\ntool fault: ting-not-ready; slower path: the same command once ready", $reason));
        }
    };
}
stop_case!(unready_stops, false, Fresh, NotReady::Silent(10), "Ting did not answer within 10 s");
stop_case!(unready_plan_stops, true, Fresh, NotReady::Silent(10), "Ting did not answer within 10 s");
stop_case!(incomplete_reach_stops, false, Reach("a/src.py"), NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial");
stop_case!(incomplete_reach_plan_stops, true, Reach("a/src.py"), NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial");

#[test]
fn full_run_ignores_unready_ting() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, TingError::NotReady(NotReady::Silent(10))));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")]);
}

#[test]
fn full_retry_keeps_finding_met_before_incomplete_reach() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Reach("b/src.py"), TingError::NotReady(NotReady::Incomplete("partial".into()))));
    let (report, result) = repo.prove("rit", None, false, true);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "Ting cannot yet tell whether the change reaches a zone's public interface.").count(), 1, "{}", report.text());
}

#[test]
fn unchanged_zone_reach_stops_before_repo_proof_launches() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Reach("b/src.py"), TingError::NotReady(NotReady::Incomplete("partial".into()))));
    let (report, result) = repo.prove("rit", None, false, false);
    assert!(repo.listed.lock().unwrap().is_empty());
    assert!(repo.runs_seen.lock().unwrap().is_empty());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(result.unwrap_err(), "4:Ting not ready, nothing run: Ting's index is incomplete: partial\ntool fault: ting-not-ready; slower path: the same command once ready");
}

#[test]
fn incomplete_reach_without_reasons_stops() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.incomplete = true;
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.runs_seen.lock().unwrap().is_empty());
    assert_eq!(result.unwrap_err(), "4:Ting not ready, nothing run: Ting answer incomplete, no reason given\ntool fault: ting-not-ready; slower path: the same command once ready");
}

fn awaited_once(repo: &Repo, started: std::time::Instant) {
    let awaited = repo.awaited.lock().unwrap();
    assert_eq!(awaited.len(), 1, "{awaited:?}");
    let wait = awaited[0].saturating_duration_since(started);
    assert!(wait <= std::time::Duration::from_secs(301), "{wait:?}");
    assert!(wait >= std::time::Duration::from_secs(290), "{wait:?}");
}

#[test]
fn stale_ting_is_synced_then_answers_narrow() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.syncs = Some(NotReady::Stale("pending changes: 0 added, 1 modified".into()));
    let started = std::time::Instant::now();
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    awaited_once(&repo, started);
}

macro_rules! waited_stop {
    ($name:ident, $error:expr, $reason:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some((Fresh, TingError::NotReady($error)));
            let started = std::time::Instant::now();
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            assert!(report.ran.is_empty(), "{}", report.text());
            assert!(repo.runs_seen.lock().unwrap().is_empty());
            assert_eq!(result.unwrap_err(), format!("4:Ting not ready, nothing run: {}\ntool fault: ting-not-ready; slower path: the same command once ready", $reason));
            awaited_once(&repo, started);
        }
    };
}
waited_stop!(stale_throughout_stops, NotReady::Stale("pending changes: 0 added, 1 modified".into()), "Ting's index is stale: pending changes: 0 added, 1 modified");
waited_stop!(ting_not_installed_stops, NotReady::Missing, "Ting is not installed: put ccting on PATH or set CJIN_CCTING to its path");

#[test]
fn left_out_stale_file_awaits_ting_once_and_answers() {
    let mut repo = Repo::new();
    repo.sparse = vec!["b/test_b.py".into()];
    repo.stale = vec!["b/test_b.py".into()];
    repo.edit("a/src.py", "2");
    let started = std::time::Instant::now();
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    awaited_once(&repo, started);
}

#[test]
fn ting_not_ready_after_launch_records_the_fault() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_after_launch = Some("Ting did not answer within 10 s".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(result.unwrap_err(), "4:Ting not ready: Ting did not answer within 10 s\ntool fault: ting-not-ready; slower path: the same command once ready");
    assert!(!repo.runs_seen.lock().unwrap().is_empty());
    assert!(report.faults.iter().any(|fault| fault.reason == "ting-not-ready"));
}
