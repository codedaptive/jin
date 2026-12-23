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
        merge_attempt(met, None, true, false, &mut report);
        assert_eq!(report.slower_paths, vec![path(TingNotReady, 2), path(Untraced, 5), path(CheckDeadline, 70)]);
        assert!(report.faults.is_empty());
    }

    #[test]
    fn narrow_errors_and_wide_work_left() {
        for (wide, expected) in [(None, "first"), (Some("second"), "first\nsecond"), (Some("first"), "first")] {
            let met = Report { refusal: Some("first".into()), ..Report::default() };
            let mut report = Report { refusal: wide.map(String::from), ..Report::default() };
            merge_attempt(met, None, true, false, &mut report);
            assert_eq!(report.refusal.as_deref(), Some(expected), "{wide:?}");
            assert_eq!(report.exit, 4, "{wide:?}");
        }
        let mut fallback = Report::default();
        merge_attempt(Report { exit: 1, total_unknown: true, ..Report::default() }, None, true, true, &mut fallback);
        assert_eq!(fallback.exit, 1);
        assert!(fallback.total_unknown);
        let placement = "ting:4:cannot locate test file\ntool fault: placement; slower path: list tests";
        let fault = ToolFault::new("placement", "list tests");
        let first = ToolFault::new("listing", "run tests");
        let last = ToolFault::new("runner", "run manually");
        let timeout = ToolFault::new("listing-timeout", "a longer [limits] build");
        let lines = |start| (start..=60).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n");
        for (error, wide_stop, expected) in [
            ("1:build failed\nerror[E0425]: x", None, "build failed\nerror[E0425]: x"),
            (format!("1:{}", lines(1)).as_str(), None, format!("10 earlier lines (71 bytes) not shown\n{}", lines(11)).as_str()),
            ("1:build failed", Some("wide stop"), "wide stop"),
        ] {
            let mut report = Report { exit: 5, stop_line: wide_stop.map(String::from), ..Report::default() };
            merge_attempt(Report::default(), Some(error.into()), true, false, &mut report);
            assert_eq!(report.exit, 1);
            assert!(report.faults.is_empty());
            assert!(report.findings.is_empty());
            assert_eq!(report.stop_line.as_deref(), Some(expected));
        }
        for (error, ok, earlier, met_findings, wide, exit, faults, findings) in [
            (Some(placement), true, vec![], vec![], vec![], 4, vec![fault.clone()], vec!["cannot locate test file"]),
            (Some("store unusable for this call: unreadable"), true, vec![], vec![], vec![], 5, vec![], vec![]),
            (Some("missing input"), true, vec![], vec![], vec![], 4, vec![ToolFault::internal()], vec!["missing input"]),
            (Some(placement), true, vec![first.clone()], vec![], vec![last.clone(), first.clone(), fault.clone()],
                4, vec![first, fault, last], vec!["cannot locate test file"]),
            (Some("missing input"), false, vec![], vec![], vec![], 5, vec![ToolFault::internal()], vec!["missing input"]),
            (None, true, vec![timeout.clone()], vec!["met finding".into()], vec![], 4, vec![timeout], vec!["met finding"]),
            (None, true, vec![], vec![], vec![], 5, vec![], vec![]),
        ] {
            let met = Report { faults: earlier, findings: met_findings, ..Report::default() };
            let mut report = Report { exit: 5, total_unknown: true, faults: wide, ..Report::default() };
            merge_attempt(met, error.map(String::from), ok, false, &mut report);
            assert_eq!(report.exit, exit, "{error:?}, ok={ok}");
            assert_eq!(report.faults, faults, "{error:?}, ok={ok}");
            assert_eq!(report.findings, findings, "{error:?}, ok={ok}");
        }
    }
}
