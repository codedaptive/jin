// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
use cjin_ting::{NotReady, TingError};
use stand_ins::{id, ran, Question::{Fresh, Reach}, Repo};

macro_rules! ting_not_ready_rows {
    ($($name:ident: ($plan:expr, $question:expr, $error:expr, $reason:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some(($question, TingError::NotReady($error)));
            let (report, result) = repo.prove("zut", Some("a"), $plan, false);
            assert_eq!(result.err(), Some(format!("4:Ting not ready, nothing run: {}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready", $reason)), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

ting_not_ready_rows! {
    unready_stops: (false, Fresh, NotReady::Silent(10), "Ting did not answer within 10 s"),
    unready_plan_stops: (true, Fresh, NotReady::Silent(10), "Ting did not answer within 10 s"),
    incomplete_reach_stops: (false, Reach("a/src.py"), NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial"),
    incomplete_reach_plan_stops: (true, Reach("a/src.py"), NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial"),
}

#[test]
fn incomplete_reach_without_notes_stops_before_launch() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.incomplete_reach = true;
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(result.err().as_deref(), Some("4:Ting not ready, nothing run: Ting's index is incomplete: its answer was not complete\ntool fault: ting-not-ready; slower path: The same command once Ting is ready"), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn unchanged_zone_reach_stops_before_repo_proof_launches() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Reach("b/src.py"), TingError::NotReady(NotReady::Incomplete("partial".into()))));
    let (report, result) = repo.prove("rit", None, false, false);
    assert_eq!(result.err().as_deref(), Some("4:Ting not ready, nothing run: Ting's index is incomplete: partial\ntool fault: ting-not-ready; slower path: The same command once Ting is ready"), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn no_ting_question_after_launch() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_after_launch = Some("Ting did not answer within 10 s".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "{}", report.text());
}

#[test]
fn ting_bound_after_launch_keeps_the_finished_run() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let stop = "ting:ccting reach was stopped at the bound --within gave this invocation";
    repo.errors.insert(id("a/test_three.py"), cjin_runner::RunError::Fatal(stop.into()));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"));
    assert!(result.unwrap_err().contains("ting-not-ready"));
}

#[test]
fn full_because_runs_without_unready_ting_and_records_the_slower_path() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, TingError::NotReady(NotReady::Silent(10))));
    let clock = std::sync::atomic::AtomicU64::new(13);
    let (report, result) = repo.prove_on_clock(&clock);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")]);
    assert_eq!(report.findings.iter().filter(|line| line.contains("Ting not ready")).count(), 1, "{}", report.text());
    assert_eq!(report.slower_paths, [cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::TingNotReady,
        met: std::time::Duration::from_secs(13),
    }]);
}

#[test]
fn missing_ting_runs_the_touched_zone_wide() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, TingError::NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")]);
    assert_eq!(report.wide.as_deref(), Some("full set, Ting not installed"));
    assert!(report.size.as_deref().unwrap_or("").contains("full set, Ting not installed"));
    assert!(!report.size.as_deref().unwrap_or("").contains("Ting not used"));
    assert_eq!(report.text().lines().last(), Some("2 tests: 0 answered, 2 ran, 0 remaining. full set, Ting not installed. exit 0"));
    assert!(report.json().contains("\"wide\":\"full set, Ting not installed\""), "{}", report.json());
}
