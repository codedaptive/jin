// codechi:test zit
mod stand_ins;

use cjin_store::{Receipts, RegistrationIndex};
use stand_ins::{id, ran, Repo};

macro_rules! stop_case {
    ($name:ident, $plan:expr, $at:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            let reason = "the database was written by a newer Jin";
            if $at { repo.unusable_at = Some(("receipt_for", reason.into())); }
            else { repo.unusable = Some(reason.into()); }
            let (report, result) = repo.prove("zut", Some("a"), $plan, false);
            assert!(report.ran.is_empty(), "{}", report.text());
            assert!(report.saved.is_empty(), "{}", report.text());
            assert!(repo.runs_seen.lock().unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
            assert!(repo.store.registrations_of(&[id("a/test_one.py")]).unwrap().latest_key.is_empty());
            let error = result.expect_err("unusable store must stop");
            assert_eq!(error, format!("4:store not ready, nothing run: {reason}\ntool fault: store-not-ready; slower path: the same command once ready"));
        }
    };
}
stop_case!(unusable_stops, false, false);
stop_case!(unusable_plan_stops, true, false);
stop_case!(read_failure_stops, false, true);

#[test]
fn full_run_runs_with_an_unusable_store_and_is_not_proven() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable = Some("the database was written by a newer Jin".into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    let error = result.expect_err("an unsaved full proof cannot succeed");
    assert_eq!(error.lines().next(), Some("4:store not ready, results not kept: the database was written by a newer Jin"));
    assert_ne!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")]);
}

#[test]
fn empty_store_selects_by_change() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert!(!report.text().contains("store-not-ready"));
}
