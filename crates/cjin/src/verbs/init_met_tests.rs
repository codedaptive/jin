use super::init_met::init_met;
use cjin_cases::{RunnerConfig, TestRoot, ToolFault};
use cjin_discovery::Refused;

const FAULT: &str = "/nonexistent/python3 is not installed\ntool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";
const O: &str = "the pytest runner's listing failed: py:other: collection error";
const T: &str = "the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed";
const F: &str = "4:the cargo listing broke\ntool fault: tool-failed; slower path: cargo metadata run by hand until it answers, then the same command";
const FL: &str = "a runner's listing failed: the cargo listing broke";

fn runners() -> Vec<RunnerConfig> {
    vec![RunnerConfig {
        name: "py".into(),
        kind: "pytest".into(),
        roots: vec![TestRoot::from("tests"), TestRoot::from("other")],
        program: None,
    }]
}

#[test]
fn init_met_names_what_the_call_met_in_order() {
    let told = cjin_runner::told_to_stop("py:other listing");
    let cases = [
        ("lone collection error", Refused {
            failed: vec!["py:other".into()],
            messages: vec!["py:other: collection error".into()],
            ..Default::default()
        }, (vec![O.to_string()], None, None)),
        ("collection error then tool fault", Refused {
            failed: vec!["py:other".into(), "py:tests".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            messages: vec!["py:other: collection error".into()],
            ..Default::default()
        }, (vec![O.to_string(), T.to_string()], Some(ToolFault::new(
            "tool-missing", "/nonexistent/python3 installed, then the same command",
        )), None)),
        ("failed build with a tool-fault root", Refused {
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            messages: vec!["py:other: 1:the build failed".into()],
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }, (vec![T.to_string()], Some(ToolFault::new(
            "tool-missing", "/nonexistent/python3 installed, then the same command",
        )), Some("the build failed".to_string()))),
        ("fatal fault", Refused {
            fatal: Some(F.into()),
            failed: vec!["py:other".into()],
            messages: vec!["py:other: the cargo listing broke".into()],
            ..Default::default()
        }, (vec![FL.to_string()], Some(ToolFault::new(
            "tool-failed", "cargo metadata run by hand until it answers, then the same command",
        )), None)),
        ("stopped root skipped", Refused {
            stopped: Some(("py:other".into(), told.clone())),
            failed: vec!["py:tests".into(), "py:other".into()],
            messages: vec!["py:tests: collection error".into(), format!("py:other: {told}")],
            ..Default::default()
        }, (vec!["the pytest runner's listing failed: py:tests: collection error".to_string()], None, None)),
    ];
    let failures: Vec<_> = cases.into_iter().map(|(name, refused, expected)| {
        (name, init_met(&runners(), &refused), expected)
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(failures.is_empty(), "failed rows (name, actual, expected): {failures:#?}");
}
