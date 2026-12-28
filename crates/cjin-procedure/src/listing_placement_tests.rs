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
    for (row, build, placement, told, ending, faults, findings) in [
        ("broken, silent", broken, silent(), false,
            Some("1:Ting not ready, nothing run: no answer\na does not compile"), vec!["ting-not-ready"], vec![]),
        ("broken, told", broken, Err(RunFault::Stopped(StopKind::Ended, "ting:told to stop".into())), true,
            Some("1:a does not compile"), vec![], vec![]),
        ("faulting, silent", None, silent(), false,
            Some("4:Ting not ready, nothing run: no answer\npy:a: a listing timed out\ntool fault: listing-timeout; slower path: retry"),
            vec!["listing-timeout", "ting-not-ready"], vec![]),
        ("faulting, bound", None, bound(), false,
            None, vec!["listing-timeout"], vec!["the bound passed before the first test could be launched; 0 test runs started. cut"]),
        ("faulting, bound without work then told", None, bound(), true, None, vec!["listing-timeout"], vec![]),
    ] {
        let mut report = Report::default();
        if build.is_none() {
            report.refusal = Some(refusal.into());
            report.add_fault(ToolFault::new("listing-timeout", "retry"));
        }
        let result = listing_placement(build.map(String::from), placement, told, &mut report);
        assert_eq!(result, ending.map_or(Ok(None), |text| Err(RunFault::Failed(text.into()))), "{row}");
        assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), faults, "{row}");
        assert_eq!(report.findings, findings, "{row}");
    }
}
