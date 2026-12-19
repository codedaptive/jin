mod keep_build {
    use crate::keep_build::keep_build;
    use crate::Proved;
    use cjin_cases::ToolFault;
    use cjin_report::Report;
    use cjin_runner::told_to_stop;

    const BOUND: &str = "the Cargo build was stopped at the bound --within gave this invocation, with every process it \
        started. Give a larger --within, or none.";

    fn check(mut result: Result<Proved, String>, expected: Result<usize, String>, faults: Vec<ToolFault>, findings: Vec<&str>) {
        let mut report = Report::default();
        keep_build(Some("ting:1:narrow".into()), &mut result, &mut report);
        assert_eq!(result.map(|proved| proved.launched), expected);
        assert_eq!(report.faults, faults);
        assert_eq!(report.findings, findings);
    }

    macro_rules! rows {
        ($($name:ident: $($arg:expr),+;)*) => {
            $(#[test]
            fn $name() { check($($arg),+); })*
        };
    }

    rows! {
        fault: Err("4:git failed\ntool fault: git; slower path: run tests".into()), Err("1:narrow".into()),
            vec![ToolFault::new("git", "run tests")], vec!["git failed"];
        success: Ok(Proved { launched: 3, ..Proved::default() }), Ok(3), vec![], vec![];
        stop: Err(told_to_stop("p:example")), Err(told_to_stop("p:example")), vec![], vec![];
        bound: Err(BOUND.into()), Err(BOUND.into()), vec![], vec![];
        build: Err("1:restart".into()), Err("1:narrow".into()), vec![], vec![];
    }
}
