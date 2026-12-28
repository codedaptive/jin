// codechi:test zut
use super::not_started_fault;
use cjin_runner::MetFault;

#[test]
fn not_started_fault_names_the_tool_fault() {
    for (label, reason, cause, first, last) in [
        (
            "not installed", "tool-missing", "not installed",
            "4:python3: python3 -m pytest: not installed",
            "tool fault: tool-missing; slower path: python3 installed, then the same command",
        ),
        (
            "could not start", "tool-failed", "python3 could not start: permission denied",
            "4:python3: python3 -m pytest: python3 could not start: permission denied",
            "tool fault: tool-failed; slower path: python3 -m pytest run by hand until it answers, then the same command",
        ),
    ] {
        let met = MetFault::new("python3", "python3 -m pytest", cause, reason, std::time::Instant::now());
        let refused = not_started_fault(met.clone());
        let text = refused.error.fatal_line().unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines, [first, last], "{label}");
        assert_eq!(refused.error.faults, [met], "{label}");
        assert!(!refused.error.started, "{label}");
        assert!(refused.inputs.is_empty(), "{label}");
    }
}
