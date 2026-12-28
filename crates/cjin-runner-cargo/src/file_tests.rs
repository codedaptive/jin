// codechi:test zut
use super::tool_missing;
use cjin_runner::{Ending, MetFault, RunError};

#[test]
fn tool_missing_is_only_a_fatal_tool_missing_fault() {
    let gone = "Cargo reported /t/debug/suite in build folder /t, but the test program was missing.\ntool fault: build-output-missing; slower path: the same command, which builds it again";
    let met = |cause: &str, reason: &str| Some(MetFault::new("t", "t", cause, reason, std::time::Instant::now()));
    let fatal = |text: &str| RunError::from(Ending::Fatal(text.into()));
    for (label, error, expected) in [
        ("fatal tool-missing", fatal("4:t: t: not installed").with_fault(met("not installed", "tool-missing")), true),
        ("fatal tool-failed", fatal("4:t: t: t could not start: denied").with_fault(met("t could not start: denied", "tool-failed")), false),
        ("fatal without a fault", fatal("4:t: t: not installed"), false),
        ("pending build-output-missing", RunError::from(Ending::Pending {
            message: "missing".into(), fault: Some(gone.into()), tracer_fault: false, changed: None,
            retry_on_change: None, reads: Vec::new(),
        }).with_fault(met("missing", "tool-missing")), false),
        ("not started", RunError::from(Ending::NotStarted { message: "t was not started".into() }), false),
    ] {
        assert_eq!(tool_missing(&error), expected, "{label}");
    }
}
