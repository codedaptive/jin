macro_rules! bound_after_last_run_case {
    ($name:ident, $outcome:expr, $exit:expr, $receipt:expr) => {
        #[test]
        fn $name() {
            use cjin_store::{Observations, Receipts, StoredOutcome};
            let mut repo = crate::stand_ins::Repo::new();
            let test = crate::stand_ins::id("a/test_one.py");
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            repo.outcomes.clear();
            repo.outcomes.insert(test.clone(), $outcome.into());
            repo.edit("a/src.py", "2");
            repo.bound_at_run_end = true;
            repo.ting_after_launch = Some("unexpected Ting question after launch".into());
            let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert!(cjin_runner::deadline().is_some_and(|end| end <= std::time::Instant::now()));
            assert_eq!(proved.launched, 1);
            assert_eq!(repo.ting_questions_after_launch.load(std::sync::atomic::Ordering::Relaxed), 0);
            assert_eq!(report.ran.len(), 1, "{}", report.text());
            assert_eq!(report.ran[0].case.id, test);
            assert_eq!(report.ran[0].outcome, $outcome);
            assert_eq!(report.exit, $exit, "{}", report.text());
            if $outcome == "pass" {
                assert!(report.stop_line.is_none(), "{}", report.text());
                assert!(report.stop_kind.is_empty(), "{:?}", report.stop_kind);
            } else {
                assert!(report.stop_line.is_some(), "{}", report.text());
                assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Failed]));
            }
            assert!(report.refusal.is_none(), "{}", report.text());
            assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
            assert!(!report.text().contains("the bound passed"), "{}", report.text());
            assert!(report.pending.is_empty(), "{}", report.text());
            let stored = repo.store.observation_of(&report.ran[0].result_id).unwrap().unwrap();
            assert_eq!(stored.outcome, StoredOutcome::Result($outcome.into()));
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), $receipt);
        }
    };
}
