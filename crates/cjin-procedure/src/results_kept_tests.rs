// codechi:test zut
use crate::results_kept::results_kept;
use cjin_cases::ToolFault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};

#[test]
fn a_refused_write_or_an_unready_store_keeps_nothing() {
    for (row, faults, result, expected) in [
        ("finished", vec![], Ok(()), true),
        ("another fault", vec![ToolFault::internal()], Err(RunFault::Failed("4:boom".into())), true),
        ("told", vec![], Err(RunFault::Stopped(StopKind::Ended, "told".into())), true),
        ("store not ready", vec![ToolFault::store_not_ready()], Ok(()), false),
        ("missing store refused write", vec![], Err(RunFault::Failed("4:a write reached a store Jin opened read-only and the store refused it (save_inventory_needing).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into())), false),
        ("cargo refused write with a fault", vec![ToolFault::internal()], Err(RunFault::Failed("4:a write reached a store Jin opened read-only and the store refused it (save_build_reads).\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into())), false),
    ] {
        let mut report = Report::default();
        for fault in faults {
            report.add_fault(fault);
        }
        assert_eq!(results_kept(&report, &result), expected, "{row}");
    }
}
