// codechi:test zut
use crate::listing_placement::listing_placement;
use cjin_cases::ToolFault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};

#[test]
fn a_failed_listing_decides_the_ending_before_placement() {
    let silent = || Err(RunFault::Failed("ting:no answer".into()));
    let broken = Some("1:a does not compile");
    let refusal = "py:a: a listing timed out\ntool fault: listing-timeout; slower path: retry";
    let bound = || Ok(Some(RunFault::Stopped(StopKind::Bound, "ting:cut".into())));
    let mut failures = Vec::new();
    for (row, build, placement, told, saved, refusal_set, ending, faults, findings, exit) in [
        ("broken, silent", broken, silent(), false, false, false,
            Err("1:Ting not ready, nothing run: no answer\na does not compile"), vec!["ting-not-ready"], vec![], 1),
        ("broken, told", broken, Err(RunFault::Stopped(StopKind::Ended, "ting:told to stop".into())), true, false, false,
            Err("1:a does not compile"), vec![], vec![], 1),
        ("faulting, silent", None, silent(), false, false, true,
            Err("4:Ting not ready, nothing run: no answer\npy:a: a listing timed out\ntool fault: listing-timeout; slower path: retry"),
            vec!["listing-timeout", "ting-not-ready"], vec![], 4),
        ("faulting, bound", None, bound(), false, false, true,
            Ok(None), vec!["listing-timeout", "no-progress"], vec![
                "the bound passed before the first test could be launched. cut",
                "0 test runs started, and neither a finished test nor the whole listing of a root was saved.",
            ], 4),
        ("faulting, bound, a listing saved", None, bound(), false, true, true,
            Ok(None), vec!["listing-timeout"], vec!["the bound passed before the first test could be launched; 0 test runs started. cut"], 0),
        ("broken, bound", broken, bound(), false, false, true,
            Ok(broken), vec!["listing-timeout"], vec!["the bound passed before the first test could be launched; 0 test runs started. cut"], 0),
        ("faulting, bound without work then told", None, bound(), true, false, true, Ok(None), vec!["listing-timeout"], vec![], 0),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut report = Report::default();
            if refusal_set {
                report.refusal = Some(refusal.into());
                report.add_fault(ToolFault::new("listing-timeout", "retry"));
            }
            let result = listing_placement(build.map(String::from), placement, told, saved, &mut report);
            assert_eq!(result, ending.map(|value| value.map(String::from)).map_err(|text| RunFault::Failed(text.into())), "{row}");
            assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), faults, "{row}");
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), findings, "{row}");
            assert_eq!(report.exit, exit, "{row}");
            if row == "faulting, bound" {
                let text = report.text();
                assert_eq!(text.matches("0 test runs started").count(), 1, "{row}: {text}");
                assert!(text.lines().last().is_some_and(|line| line.starts_with("tool fault: listing-timeout")), "{row}: {text}");
            }
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
