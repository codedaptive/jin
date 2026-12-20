use crate::restart_report::restart_report;
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{Ran, Report};

macro_rules! restart_case {
    ($name:ident, $saved:expr, $ids:expr, $expected:expr, $twice:expr) => {
        #[test]
        fn $name() {
            let saved: &[&str] = $saved;
            let ids: &[&str] = $ids;
            let expected: &[&str] = $expected;
            let fault = ToolFault::new("placement", "list tests");
            let mut report = Report {
                saved: saved.iter().map(|id| (*id).into()).collect(),
                ran: ids.iter().map(|id| Ran {
                    case: TestCase { id: (*id).into(), runner: "py".into(), kind: TestKind::Pytest { node: (*id).into() } },
                    outcome: "pass".into(), why_error: String::new(), reason: None, seconds: 0.0, result_id: (*id).into(),
                    output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
                }).collect(),
                faults: vec![fault.clone()],
                findings: vec!["finding".into()],
                ..Report::default()
            };
            let old = restart_report(&mut report);
            assert_eq!(report.saved, expected);
            assert!(report.ran.is_empty());
            assert!(report.faults.is_empty());
            assert!(report.findings.is_empty());
            assert_eq!(old.saved, saved);
            assert_eq!(old.ran.iter().map(|run| run.result_id.as_str()).collect::<Vec<_>>(), ids);
            assert_eq!(old.faults, [fault]);
            assert_eq!(old.findings, ["finding"]);
            if $twice {
                let old = restart_report(&mut report);
                assert_eq!(old.saved, expected);
                assert_eq!(report.saved, expected);
                assert!(report.ran.is_empty());
            }
        }
    };
}

restart_case!(ignores_empty_ids, &[], &["r1", "", "r2"], &["r1", "r2"], false);
restart_case!(preserves_saved_ids, &["r0"], &["r1"], &["r0", "r1"], false);
restart_case!(preserves_ids_across_second_restart, &["r0"], &["r1"], &["r0", "r1"], true);
restart_case!(deduplicates_ids, &["r0"], &["r1", "r0", "r1"], &["r0", "r1"], false);
