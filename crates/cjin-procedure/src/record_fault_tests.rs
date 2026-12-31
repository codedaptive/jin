mod record_fault {
    use crate::record_fault::record_fault;
    use cjin_cases::ToolFault;
    use cjin_report::{LateFault, Report};
    use std::time::Instant;

    fn check(error: &str, late: Option<Instant>, faults: Vec<ToolFault>, findings: Vec<&str>, outranks: bool) {
        let mut report = Report::default();
        record_fault(&mut report, error, late);
        assert_eq!(report.faults, faults);
        assert_eq!(report.findings, findings);
        let late: Vec<LateFault> = late.into_iter()
            .flat_map(|met| faults.iter().map(move |fault| LateFault { fault: fault.clone(), met })).collect();
        assert_eq!(report.late_faults, late);
        assert_eq!(report.faults_outrank(), outranks);
    }

    macro_rules! rows {
        ($($name:ident: $($arg:expr),+;)*) => {
            $(#[test]
            fn $name() { check($($arg),+); })*
        };
    }

    rows! {
        named: "ting:4:git failed\ntool fault: git; slower path: run tests",
            None, vec![ToolFault::new("git", "run tests")], vec!["git failed"], true;
        late: "ting:4:git failed\ntool fault: git; slower path: run tests",
            Some(Instant::now()), vec![ToolFault::new("git", "run tests")], vec!["git failed"], false;
        plain: "missing input", None, vec![ToolFault::new("internal", "the tests run by their own tool, without Jin")],
            vec!["missing input"], true;
        build: "ting:1:build failed", None, vec![], vec![], false;
        unusable: "store unusable for this call: unreadable", None, vec![], vec![], false;
    }
}
