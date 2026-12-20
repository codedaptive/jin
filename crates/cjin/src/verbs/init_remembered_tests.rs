use super::init_remembered::init_remembered;
use cjin_cases::{RunnerConfig, TestRoot};
use cjin_discovery::Refused;

const FAULT: &str = "/nonexistent/python3 is not installed\ntool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";

fn runners() -> Vec<RunnerConfig> {
    vec![RunnerConfig {
        name: "py".into(),
        kind: "pytest".into(),
        roots: vec![TestRoot::from("tests"), TestRoot::from("other")],
        program: None,
    }]
}

#[test]
fn remembered_skips_tool_fault_roots_and_keeps_each_roots_own_message() {
    let cases = [
        (
            "faulted root",
            Refused {
                visited: vec!["py:tests".into(), "py:other".into()],
                failed: vec!["py:tests".into(), "py:other".into()],
                faulted: vec![("py:tests".into(), FAULT.into())],
                messages: vec!["py:other: collection error".into()],
                ..Default::default()
            },
            Ok(vec![("py:other".to_string(), Some("py:other: collection error".to_string()))]),
        ),
        (
            "longer root's message",
            Refused {
                visited: vec!["py:tests".into()],
                failed: vec!["py:tests".into()],
                messages: vec!["py:tests_slow: not mine".into(), "py:tests: mine".into()],
                ..Default::default()
            },
            Ok(vec![("py:tests".to_string(), Some("py:tests: mine".to_string()))]),
        ),
        (
            "a stop keeps nothing",
            Refused {
                visited: vec!["py:tests".into()],
                failed: vec!["py:other".into()],
                stopped: Some(("py:other".into(), cjin_runner::told_to_stop("py:other listing"))),
                ..Default::default()
            },
            Err(cjin_runner::told_to_stop("py:other listing")),
        ),
    ];
    let results: Vec<_> = cases.into_iter().map(|(name, refused, expected)| {
        (name, init_remembered(&runners(), &refused), expected)
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(results.is_empty(), "failed rows (name, actual, expected): {results:#?}");
}
