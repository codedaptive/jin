mod merge_attempt {
    use crate::merge_attempt::merge_attempt;
    use cjin_cases::{TestCase, TestKind, ToolFault};
    use cjin_report::{Ran, Report};

    #[derive(Default)]
    struct Row {
        met_runs: &'static [(&'static str, &'static str)],
        restart_runs: &'static [(&'static str, &'static str)],
        restart_pending: &'static [&'static str],
        expected_pending: &'static [&'static str],
        met_not_run: &'static [&'static str],
        restart_not_run: &'static [&'static str],
        met_findings: &'static [&'static str],
        restart_findings: &'static [&'static str],
        ok: bool,
        expected_runs: &'static [(&'static str, &'static str)],
        expected_not_run: &'static [&'static str],
        expected_findings: &'static [&'static str],
        added: usize,
    }

    fn check_row(row: Row) {
        let runs = |values: &[(&str, &str)]| values.iter().map(|(id, result)| Ran {
            case: TestCase { id: (*id).into(), runner: "py".into(), kind: TestKind::Pytest { node: (*id).into() } },
            outcome: "pass".into(), why_error: String::new(), reason: None, seconds: 0.0, result_id: (*result).into(),
            output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
        }).collect();
        let strings = |values: &[&str]| values.iter().map(|value| (*value).to_string()).collect();
        let met = Report {
            ran: runs(row.met_runs), not_run: strings(row.met_not_run), findings: strings(row.met_findings),
            ..Report::default()
        };
        let mut report = Report {
            inventory: 7, ran: runs(row.restart_runs), not_run: strings(row.restart_not_run),
            pending: row.restart_pending.iter().map(|id| (TestCase {
                id: (*id).into(), runner: "py".into(), kind: TestKind::Pytest { node: (*id).into() },
            }, vec![])).collect(),
            findings: strings(row.restart_findings), ..Report::default()
        };
        merge_attempt(met, None, None, row.ok, &mut report);
        let actual: Vec<_> = report.ran.iter().map(|run| (run.case.id.as_str(), run.result_id.as_str())).collect();
        assert_eq!(actual, row.expected_runs);
        assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), row.expected_pending);
        assert_eq!(report.remaining, row.expected_pending.len());
        assert_eq!(report.inventory, 7 + row.added);
        assert_eq!(report.not_run, row.expected_not_run);
        assert_eq!(report.findings, row.expected_findings);
    }

    #[test]
    fn restart_run_wins() {
        check_row(Row {
            met_runs: &[("py:test_a", "narrow")], restart_runs: &[("py:test_a", "restart")],
            expected_runs: &[("py:test_a", "restart")], ..Row::default()
        });
    }

    #[test]
    fn narrow_run_is_kept() {
        check_row(Row {
            met_runs: &[("py:test_a", "narrow")], restart_runs: &[("py:test_b", "restart")],
            expected_runs: &[("py:test_b", "restart"), ("py:test_a", "narrow")], added: 1, ..Row::default()
        });
    }

    #[test]
    fn narrow_run_replaces_restart_pending() {
        check_row(Row {
            met_runs: &[("py:test_a", "narrow")], restart_pending: &["py:test_a", "py:test_b"],
            expected_runs: &[("py:test_a", "narrow")], expected_pending: &["py:test_b"], ..Row::default()
        });
    }

    #[test]
    fn narrow_work_left_is_deduplicated() {
        check_row(Row {
            met_not_run: &["waiting", "waiting", "already"], restart_not_run: &["already"],
            expected_not_run: &["already", "waiting"], ..Row::default()
        });
    }

    #[test]
    fn failed_restart_leaves_told_stop_work() {
        check_row(Row {
            met_findings: &["ting:4:a listing was stopped because Jin was told to stop"],
            expected_not_run: &["a listing was stopped because Jin was told to stop"], ..Row::default()
        });
    }

    #[test]
    fn failed_restart_leaves_bound_stop_work() {
        check_row(Row {
            met_findings: &["4:ting:a listing was stopped at the bound --within gave this invocation"],
            expected_not_run: &["a listing was stopped at the bound --within gave this invocation"], ..Row::default()
        });
    }

    #[test]
    fn stopped_restart_leaves_told_stop_work() {
        check_row(Row {
            met_findings: &["ting:4:a listing was stopped because Jin was told to stop"],
            restart_findings: &["ting:4:a listing was stopped because Jin was told to stop"], ok: true,
            expected_not_run: &["a listing was stopped because Jin was told to stop"],
            expected_findings: &["ting:4:a listing was stopped because Jin was told to stop"], ..Row::default()
        });
    }

    #[test]
    fn completed_restart_names_told_stop_once() {
        check_row(Row {
            met_findings: &["ting:4:a listing was stopped because Jin was told to stop"], ok: true,
            expected_findings: &["ting:4:a listing was stopped because Jin was told to stop"], ..Row::default()
        });
    }

    #[test]
    fn errored_restart_counts_its_pending_rows() {
        check_row(Row {
            restart_pending: &["py:test_a"], expected_pending: &["py:test_a"], ..Row::default()
        });
    }

    #[test]
    fn pending_restart_leaves_told_stop_work() {
        check_row(Row {
            met_findings: &["ting:4:a listing was stopped because Jin was told to stop"],
            restart_pending: &["py:test_c", "py:test_d", "py:test_e"],
            expected_pending: &["py:test_c", "py:test_d", "py:test_e"], ok: true,
            expected_not_run: &["a listing was stopped because Jin was told to stop"], ..Row::default()
        });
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
            merge_attempt(met, Some(error.into()), None, ok, &mut report);
            assert_eq!(report.exit, exit, "{error}, ok={ok}");
            assert_eq!(report.faults, faults, "{error}, ok={ok}");
            assert_eq!(report.findings, findings, "{error}, ok={ok}");
        }
        let mut report = Report::default();
        merge_attempt(Report::default(), Some("1:a does not compile".into()), None, true, &mut report);
        assert_eq!((report.build_failed, report.exit), (true, 1));
    }
}
