// codechi:test zut
use crate::later_placement_error::later_placement_error;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

const TOLD: &str = "ting:ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";

#[test]
fn a_later_placement_error_is_a_told_stop_its_own_fault_or_ting_not_ready() {
    let met = Instant::now();
    let not_ready = ToolFault::new("ting-not-ready", "The same command once Ting is ready");
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let told_by = |kind: StopKind| (RunFault::Stopped(kind, TOLD.to_owned()), Some((kind, TOLD.to_owned())));
    for (label, (error, told), faults, findings, carried) in [
        ("told to stop", told_by(StopKind::Ended), vec![], vec!["earlier"], vec!["prior"]),
        ("told to stop before the call started", told_by(StopKind::Refused), vec![], vec!["earlier"], vec!["prior"]),
        ("Ting not ready", (failed("ting:Ting has no index of /r"), None), vec![not_ready.clone()],
            vec!["earlier", "Ting not ready, nothing run: Ting has no index of /r"],
            vec!["prior", "Ting not ready, nothing run: Ting has no index of /r"]),
        ("a tool fault's text", (failed("ting:gone\ntool fault: git; slower path: retry"), None), vec![ToolFault::new("git", "retry")],
            vec!["earlier", "gone"], vec!["prior", "gone"]),
        ("a tool fault whose cause is already named", (failed("ting:earlier\ntool fault: git; slower path: retry"), None),
            vec![ToolFault::new("git", "retry")], vec!["earlier"], vec!["prior", "earlier"]),
        ("a tool fault with no cause", (failed("ting:tool fault: git; slower path: retry"), None), vec![ToolFault::new("git", "retry")],
            vec!["earlier"], vec!["prior"]),
        ("unmarked text with no cause is the internal fault", (failed("boom"), None),
            vec![ToolFault::new("internal", "the tests run by their own tool, without Jin")],
            vec!["earlier", "boom"], vec!["prior", "boom"]),
        ("text that is no whole tool fault", (failed("ting:gone\ntool fault: git"), None), vec![not_ready],
            vec!["earlier", "Ting not ready, nothing run: gone\ntool fault: git"],
            vec!["prior", "Ting not ready, nothing run: gone\ntool fault: git"]),
    ] {
        let mut report = Report { findings: vec!["earlier".into()], ..Report::default() };
        let mut causes = vec!["prior".to_string()];
        assert_eq!(later_placement_error(&error, met, &mut report, &mut causes), told, "{label}");
        assert_eq!(report.faults, faults, "{label}");
        let late: Vec<LateFault> = faults.into_iter().map(|fault| LateFault { fault, met }).collect();
        assert_eq!(report.late_faults, late, "{label}");
        assert_eq!(report.findings, findings, "{label}");
        assert_eq!(causes, carried, "{label}");
        assert_eq!(report.stop_line, None, "{label}");
    }
}
