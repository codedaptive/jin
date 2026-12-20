mod merge_attempt {
    use crate::merge_attempt::merge_attempt;
    use cjin_cases::ToolFault;
    use cjin_report::{Report, SlowerPath, SlowerReason};
    use std::time::Duration;

    #[test]
    fn slower_paths_keep_first_order_and_earliest_moments() {
        use SlowerReason::{CheckDeadline, TingNotReady, Untraced};
        let path = |reason, seconds| SlowerPath { reason, met: Duration::from_secs(seconds) };
        let met = Report { slower_paths: vec![path(TingNotReady, 2), path(Untraced, 8)], ..Report::default() };
        let mut report = Report {
            slower_paths: vec![path(Untraced, 5), path(CheckDeadline, 70), path(TingNotReady, 9)],
            ..Report::default()
        };
        merge_attempt(met, None, true, &mut report);
        assert_eq!(report.slower_paths, vec![path(TingNotReady, 2), path(Untraced, 5), path(CheckDeadline, 70)]);
        assert!(report.faults.is_empty());
    }

    #[test]
    fn narrow_errors_and_wide_work_left() {
        let placement = "ting:4:cannot locate test file\ntool fault: placement; slower path: list tests";
        let fault = ToolFault::new("placement", "list tests");
        let first = ToolFault::new("listing", "run tests");
        let last = ToolFault::new("runner", "run manually");
        let lines = |start| (start..=60).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n");
        for (error, ok, earlier, wide, exit, faults, findings) in [
            (placement, true, vec![], vec![], 4, vec![fault.clone()], vec!["cannot locate test file"]),
            ("store unusable for this call: unreadable", true, vec![], vec![], 5, vec![], vec![]),
            ("missing input", true, vec![], vec![], 4, vec![ToolFault::internal()], vec!["missing input"]),
            ("1:build failed\nerror[E0425]: x", true, vec![], vec![], 1, vec![],
                vec!["build failed\nerror[E0425]: x"]),
            (format!("1:{}", lines(1)).as_str(), true, vec![], vec![], 1, vec![],
                vec![format!("10 earlier lines (71 bytes) not shown\n{}", lines(11)).as_str()]),
            (placement, true, vec![first.clone()], vec![last.clone(), first.clone(), fault.clone()],
                4, vec![first, fault, last], vec!["cannot locate test file"]),
            ("missing input", false, vec![], vec![], 5, vec![ToolFault::internal()], vec!["missing input"]),
        ] {
            let met = Report { faults: earlier, ..Report::default() };
            let mut report = Report { exit: 5, total_unknown: true, faults: wide, ..Report::default() };
            merge_attempt(met, Some(error.into()), ok, &mut report);
            assert_eq!(report.exit, exit, "{error}, ok={ok}");
            assert_eq!(report.faults, faults, "{error}, ok={ok}");
            assert_eq!(report.findings, findings, "{error}, ok={ok}");
        }
    }
}
