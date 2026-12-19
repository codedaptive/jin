mod record_fault {
    use crate::record_fault::record_fault;
    use cjin_cases::ToolFault;
    use cjin_report::Report;

    fn check(error: &str, faults: Vec<ToolFault>, findings: Vec<&str>) {
        let mut report = Report::default();
        record_fault(&mut report, error);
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
        named: "ting:4:git failed\ntool fault: git; slower path: run tests",
            vec![ToolFault::new("git", "run tests")], vec!["git failed"];
        plain: "missing input", vec![ToolFault::new("internal", "the tests run by their own tool, without Jin")],
            vec!["missing input"];
        build: "ting:1:build failed", vec![], vec![];
        unusable: "store unusable for this call: unreadable", vec![], vec![];
    }
}
