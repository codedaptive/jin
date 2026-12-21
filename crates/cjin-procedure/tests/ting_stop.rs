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
    assert_eq!(result.unwrap_err(), "4:Ting not ready, nothing run: Ting's index is incomplete: its answer was not complete\ntool fault: ting-not-ready; slower path: the same command once ready");
}
