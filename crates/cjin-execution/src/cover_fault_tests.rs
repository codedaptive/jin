// codechi:test zut
use super::cover_fault;
use cjin_cases::ToolFault;
use cjin_runner::Ending;
use cjin_tracer::Traced;
use std::time::{Duration, Instant, SystemTime};

#[test]
fn cover_fault_carries_the_tool_fault() {
    let (fault, cause) = ToolFault::no_home("~/x");
    let refused = cover_fault((fault.clone(), cause.clone()), None);
    assert!(refused.launched.is_none());
    assert_eq!(refused.error.ending, Ending::Fatal(fault.error(&cause)));
    assert_eq!(refused.error.fatal_line(), Some(fault.error(&cause)));
    assert!(refused.error.started);
    assert_eq!(refused.error.faults.len(), 1);
    assert_eq!(refused.error.faults[0].fault, fault);
    assert_eq!(refused.error.faults[0].cause, cause);
    assert!(refused.inputs.is_empty());
}

#[test]
fn cover_fault_keeps_the_launched_run() {
    let (started, ended) = (SystemTime::UNIX_EPOCH, SystemTime::UNIX_EPOCH + Duration::from_secs(7));
    let begun = Instant::now();
    let ran = crate::launched_run::launched_run(&Traced::default(), started, begun, (ended, begun));
    let refused = cover_fault(ToolFault::no_home("~/x"), Some(ran));
    assert_eq!(refused.launched.map(|run| (run.started, run.ended_at)), Some((started, ended)));
}
