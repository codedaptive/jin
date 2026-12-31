macro_rules! fresh_not_ready_bound_case {
    ($name:ident, $error:expr, $reason:expr, $tie:expr) => {
        #[test]
        fn $name() {
            use std::sync::atomic::AtomicU64;
            use std::time::Instant;
            let mut repo = crate::stand_ins::Repo::new();
            repo.edit("a/src.py", "2");
            repo.stale = vec!["a/test_one.py".into()];
            repo.fresh_error = Some($error);
            repo.bound_after_fresh_until = !$tie;
            repo.bound_at_fresh_until = $tie;
            let clock = AtomicU64::new(301);
            let (report, result) = repo.prove_picked_on_clock(&clock);
            let error = crate::stand_ins::failed(result);
            assert!(error.starts_with("4:Ting not ready, nothing run:"), "{error}");
            assert!(error.contains($reason), "{error}");
            assert!(error.contains("tool fault: ting-not-ready"), "{error}");
            assert!(cjin_runner::deadline().is_some_and(|end| end <= Instant::now()));
            assert_eq!(repo.fresh_checks.lock().unwrap().len(), 1);
            let awaited = repo.awaited.lock().unwrap();
            assert_eq!(awaited.len(), 1);
            assert_eq!(*repo.fresh_until.lock().unwrap(), [awaited[0]]);
            if $tie {
                assert_eq!(cjin_runner::deadline(), Some(awaited[0]));
            } else {
                assert!(cjin_runner::deadline().unwrap() > awaited[0]);
            }
            assert!(report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
            assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
        }
    };
}
