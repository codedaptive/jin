// codechi:test zut
use super::cover_fault;
use cjin_cases::ToolFault;
use cjin_runner::Ending;

#[test]
fn cover_fault_carries_the_tool_fault() {
    let (fault, cause) = ToolFault::no_home("~/x");
    let refused = cover_fault((fault.clone(), cause.clone()));
    assert_eq!(refused.error.ending, Ending::Fatal(fault.error(&cause)));
    assert_eq!(refused.error.fatal_line(), Some(fault.error(&cause)));
    assert!(refused.error.started);
    assert_eq!(refused.error.faults.len(), 1);
    assert_eq!(refused.error.faults[0].fault, fault);
    assert_eq!(refused.error.faults[0].cause, cause);
    assert!(refused.inputs.is_empty());
}
