mod keep_build {
    use crate::keep_build::keep_build;
    use crate::Proved;
    use cjin_cases::ToolFault;
    use cjin_report::Report;
    use cjin_runner::told_to_stop;

    const BOUND: &str = "the Cargo build was stopped at the bound --within gave this invocation, with every process it \
        started. Give a larger --within, or none.";

    fn check(mut result: Result<Proved, String>, expected: Result<usize, String>, faults: Vec<ToolFault>,
        findings: Vec<&str>, not_run: Vec<&str>) {
        let mut report = Report::default();
        keep_build(Some("ting:1:narrow".into()), &mut result, &mut report, 0);
        assert_eq!(result.map(|proved| proved.launched), expected);
        assert_eq!(report.faults, faults);
        assert_eq!(report.findings, findings);
        assert_eq!(report.not_run, not_run);
    }

    macro_rules! rows {
        ($($name:ident: $($arg:expr),+;)*) => {
            $(#[test]
            fn $name() { check($($arg),+); })*
        };
    }

    #[test]
    fn walk_stop() {
        let mut result = Ok(Proved::default());
        let mut report = Report::default();
        report.findings = vec![told_to_stop("walk"), "other".into(), told_to_stop("walk"), BOUND.into()];
        report.not_run.push(BOUND.into());
        keep_build(Some("1:narrow".into()), &mut result, &mut report, 4);
        assert_eq!(result.unwrap_err(), "1:narrow");
        assert_eq!(report.findings, ["other"]);
        assert_eq!(report.not_run, [BOUND, "walk was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."]);
        assert!(report.faults.is_empty());
    }

    #[test]
    fn narrow_stop_finding_does_not_stop_successful_restart() {
        let mut result = Ok(Proved::default());
        let mut report = Report::default();
        report.findings = vec!["restart".into(), BOUND.into()];
        keep_build(Some("1:narrow".into()), &mut result, &mut report, 1);
        assert!(result.is_ok());
        assert_eq!(report.findings, ["restart", BOUND]);
        assert!(report.not_run.is_empty());
    }

    #[test]
    fn stopped_restart_keeps_each_stop_once() {
        let mut result = Err(format!("4:{BOUND}"));
        let mut report = Report::default();
        report.findings = vec![told_to_stop("walk"), BOUND.into(), told_to_stop("walk"), BOUND.into()];
        keep_build(Some("1:narrow".into()), &mut result, &mut report, 3);
        assert_eq!(result.unwrap_err(), "1:narrow");
        assert_eq!(report.findings, [BOUND]);
        assert_eq!(report.not_run, [BOUND, "walk was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."]);
    }

    rows! {
        prefixed_bound: Err(format!("4:{BOUND}")), Err("1:narrow".into()), vec![], vec![], vec![BOUND];
        fault: Err("4:git failed\ntool fault: git; slower path: run tests".into()), Err("1:narrow".into()),
            vec![ToolFault::new("git", "run tests")], vec!["git failed"], vec![];
        success: Ok(Proved { launched: 3, ..Proved::default() }), Ok(3), vec![], vec![], vec![];
        stop: Err(told_to_stop("p:example")), Err("1:narrow".into()), vec![], vec![],
            vec!["p:example was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."];
        bound: Err(BOUND.into()), Err("1:narrow".into()), vec![], vec![], vec![BOUND];
        build: Err("1:restart".into()), Err("1:narrow".into()), vec![], vec![], vec![];
    }
}
