use super::init_stop::init_stop;
use cjin_cases::{RunnerConfig, TestRoot};
use cjin_discovery::Refused;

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
fn init_stop_returns_the_stop_and_a_failed_build_outranks_it() {
    let cases = [
        ("no stop", Refused::default(), None),
        ("stop", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            ..Default::default()
        }, Some("told to stop".to_string())),
        ("failed build", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }, Some("1:the build failed".to_string())),
        ("tool fault", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            fatal: Some("4:x\ntool fault: internal; slower path: y".into()),
            ..Default::default()
        }, Some("told to stop".to_string())),
        ("stop after a tool fault", Refused {
            stopped: Some(("py:other".into(), "told to stop".into())),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }, Some(format!("{T}\ntold to stop"))),
        ("failed build after a tool fault", Refused {
            stopped: Some(("py:other".into(), "told to stop".into())),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }, Some(format!("1:{T}\nthe build failed"))),
    ];
    let results: Vec<_> = cases.into_iter().map(|(name, refused, expected)| {
        (name, init_stop(&runners(), &refused), expected)
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(results.is_empty(), "failed rows (name, actual, expected): {results:#?}");
}
