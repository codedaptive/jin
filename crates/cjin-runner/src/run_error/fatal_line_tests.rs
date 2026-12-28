use crate::{Ending, MetFault, RunError};
use cjin_cases::ToolFault;
use std::time::Instant;

#[test]
fn fatal_line_renders_only_the_first_fault_or_the_fatal_message() {
    let first = MetFault { cause: "absent".into(), fault: ToolFault::new("tool-missing", "install"), met: Instant::now() };
    let second = MetFault { cause: "later".into(), fault: ToolFault::internal(), met: Instant::now() };
    for (name, error, expected) in [
        ("not fatal", RunError::from(Ending::Partial).with_fault(Some(first.clone())), None),
        ("fatal alone", RunError::from(Ending::Fatal("4:x".into())), Some("4:x")),
        ("fatal with fault", RunError::from(Ending::Fatal("other".into())).with_fault(Some(first)).with_fault(Some(second)),
            Some("4:absent\ntool fault: tool-missing; slower path: install")),
    ] {
        assert_eq!(error.fatal_line().as_deref(), expected, "{name}");
    }
}
