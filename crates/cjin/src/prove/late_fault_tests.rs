// codechi:test zut
use super::late_fault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};

#[test]
fn late_fault() {
    let git = "4:git worktree list failed\ntool fault: git; slower path: g";
    for (ended, late, findings) in [
        (Ok(()), vec![], vec![]),
        (Err(RunFault::Failed(git.into())), vec!["git"], vec!["git worktree list failed"]),
        (Err(RunFault::Failed("4:locked".into())), vec!["internal"], vec!["locked"]),
        (Err(RunFault::Stopped(StopKind::Ended, "told".into())), vec![], vec![]),
    ] {
        let mut report = Report::default();
        late_fault::late_fault(ended.clone(), &mut report);
        let reasons: Vec<_> = report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect();
        assert_eq!(reasons, late, "{ended:?}");
        assert_eq!(report.findings, findings, "{ended:?}");
        assert!(!report.faults_outrank(), "{ended:?}");
    }
}
