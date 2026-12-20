use super::init_fault_line::init_fault_line;
use cjin_cases::{RunnerConfig, TestRoot, ToolFault};

const FAULT: &str = "/nonexistent/python3 is not installed\ntool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";
const T: &str = "the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed";

fn runners() -> Vec<RunnerConfig> {
    vec![RunnerConfig {
        name: "py".into(),
        kind: "pytest".into(),
        roots: vec![TestRoot::from("tests"), TestRoot::from("other")],
        program: None,
    }]
}

#[test]
fn init_fault_line_splits_the_tool_fault_from_its_cause() {
    let cases = [
        ("tool fault", "py:tests", FAULT, (T.to_string(), ToolFault::new(
            "tool-missing", "/nonexistent/python3 installed, then the same command",
        ))),
        ("internal fault", "py:tests", "it broke", (
            "the pytest runner's listing failed: py:tests: it broke".to_string(), ToolFault::internal(),
        )),
    ];
    let results: Vec<_> = cases.into_iter().map(|(name, source, message, expected)| {
        (name, init_fault_line(&runners(), source, message), expected)
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(results.is_empty(), "failed rows (name, actual, expected): {results:#?}");
}
