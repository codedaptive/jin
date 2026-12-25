// codechi:test zut
use crate::ending_kept::ending_kept;
use cjin_cases::{ToolFault, STORE_NOT_READY};
use cjin_report::Report;

#[test]
fn core_s_mark_decides_and_otherwise_a_store_fault_or_a_failed_store_is_not_kept() {
    let not_ready = || vec![ToolFault::new(STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first")];
    for (row, stop_kept, faults, store_failed, expected) in [
        ("core kept the stop", Some(true), vec![], false, true),
        ("core kept the stop, a store fault after it", Some(true), not_ready(), false, true),
        ("core kept the stop, the store failed", Some(true), vec![], true, false),
        ("core did not keep the stop, the save succeeded", Some(false), vec![], false, false),
        ("no mark, nothing wrong", None, vec![], false, true),
        ("no mark, another fault", None, vec![ToolFault::internal()], false, true),
        ("no mark, the store not ready", None, not_ready(), false, false),
        ("no mark, the store failed", None, vec![], true, false),
    ] {
        let report = Report { stop_kept, faults, ..Report::default() };
        assert_eq!(ending_kept(&report, store_failed), expected, "{row}");
    }
}
