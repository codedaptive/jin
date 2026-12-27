macro_rules! bound_wait_case {
    ($name:ident, $sparse:expr, $roots:expr, $reads:expr, $syncs:expr, $failure:expr) => {
        #[test]
        fn $name() {
            use cjin_store::Receipts;
            let mut repo = crate::stand_ins::Repo::new();
            repo.sparse = $sparse.iter().map(|path| path.to_string()).collect();
            repo.edit("a/src.py", "2");
            repo.syncs = $syncs;
            repo.ting_fails = $failure;
            let end = std::time::Instant::now();
            repo.bound_on_left_out = Some(end);
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
            assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
            assert!(!report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
            let refusal = report.refusal.as_deref().unwrap_or("");
            let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said no state.", repo.top().display());
            let left = format!("the bound passed before the first test could be launched; {}", $roots);
            assert_eq!(refusal.lines().collect::<Vec<_>>(), [wait.as_str(), left.as_str()]);
            assert!(crate::stand_ins::in_order(&report.text(), &[&wait, &left, "0 test runs started, and neither", "tool fault: no-progress"]), "{}", report.text());
            assert_eq!(report.text().matches(&wait).count(), 1, "{}", report.text());
            assert!(!refusal.contains("test runs started") && !refusal.contains("tool fault:"), "{refusal}");
            assert!(report.findings.iter().any(|line| line == "0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{}", report.text());
            assert!(!report.findings.iter().any(|line| line.starts_with("the bound passed")), "{}", report.text());
            assert!(!report.text().contains("Ting not ready"), "{}", report.text());
            assert!(report.wide.is_none(), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
            let awaited = repo.awaited.lock().unwrap();
            assert_eq!(awaited.len(), 1);
            assert!(awaited[0] >= end + std::time::Duration::from_secs(300), "{awaited:?}");
            assert_eq!(*repo.git_reads.lock().unwrap(), $reads);
            assert_eq!(*repo.git_reads_at_wait.lock().unwrap(), [$reads.to_vec()]);
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        }
    };
}
