// codechi:test rit
mod stand_ins;

use cjin_rows::{Row, CLAIM};
use cjin_store::{Observations, Recorded, RegistrationIndex};
use stand_ins::Repo;

const KEPT: &str = "py:a/test_one.py::test_one";
const STOPPED: &str = "py:a/test_one.py::test_stopped";

macro_rules! bounded_cases {
    ($($name:ident: $ignored_failure:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.outcomes.insert(STOPPED.into(), "pass".into());
            repo.bounded.push(STOPPED.into());
            if $ignored_failure {
                repo.ignored.push(KEPT.into());
                repo.include_ignored = true;
                repo.outcomes.insert(KEPT.into(), "fail".into());
            }
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            result.unwrap();
            assert_eq!(report.ran.len(), 1, "{}", report.text());
            assert_eq!(report.ran[0].case.id, KEPT);
            assert!(report.pending.iter().any(|(case, _)| case.id == STOPPED), "{}", report.text());
            assert!(report.refusal.is_none(), "{}", report.text());
            let registrations = repo.store.registrations_of(&[KEPT.into()]).unwrap();
            let cjin_store::Newest::Usable(key) = &registrations.latest_key[KEPT] else { panic!("kept run has no usable newest key") };
            if $ignored_failure {
                assert_eq!(report.ran[0].outcome, "error", "bounded kept ignored failure");
                assert_eq!(report.ran[0].why_error, "an ignored test failed; Jin cannot tell a failing live service from failing code");
                let observations = repo.store.observations_of(&[KEPT.into()]).unwrap();
                let runs: Vec<_> = observations[&(KEPT.into(), key.clone())].iter().map(|recorded| {
                    let Recorded::Read(run) = recorded else { panic!("missing kept run") };
                    run
                }).collect();
                assert_eq!(runs[0].outcome, "error");
            } else {
                let claim = Row::new(CLAIM, "a/src.py", "2");
                assert!(report.ran[0].rows.contains(&claim), "bounded kept run is missing claim row {claim:?}: {:?}", report.ran[0].rows);
                assert!(repo.store.rows_of(KEPT, key).unwrap().contains(&claim));
            }
        })+
    };
}

bounded_cases! {
    kept_ignored_failure_is_error: true,
    kept_run_has_claim_row: false,
}
