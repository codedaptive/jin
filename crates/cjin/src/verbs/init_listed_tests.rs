use super::init_listed::{listing_failures, remembered, stop_of};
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
fn remembered_excludes_faults_and_stops() {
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
            vec![("py:other".to_string(), Some("py:other: collection error".to_string()))],
        ),
        (
            "stopped listing",
            Refused {
                visited: vec!["py:tests".into()],
                stopped: Some(("py:other".into(), "told to stop".into())),
                ..Default::default()
            },
            vec![],
        ),
    ];
    let results: Vec<_> = cases.into_iter().map(|(name, refused, expected)| {
        (name, remembered(&runners(), &refused), expected)
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(results.is_empty(), "failed rows (name, actual, expected): {results:#?}");
}

#[test]
fn listing_failures_reports_faults_and_collection_errors() {
    let cases = [
        ("tool fault", Refused {
            failed: vec!["py:tests".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }),
        ("collection error", Refused {
            failed: vec!["py:other".into()],
            messages: vec!["py:other: collection error".into()],
            ..Default::default()
        }),
        ("internal fault", Refused {
            failed: vec!["py:tests".into()],
            faulted: vec![("py:tests".into(), "it broke".into())],
            ..Default::default()
        }),
    ];
    let results: Vec<_> = cases.into_iter().filter_map(|(name, refused)| {
        let actual = listing_failures(&runners(), &refused);
        let correct = match (name, &actual) {
            ("tool fault", Err(e)) => e.starts_with("4:")
                && e.lines().last() == Some("tool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command")
                && e.contains("the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed")
                && e.matches("tool fault:").count() == 1,
            ("collection error", Ok(lines)) => lines == &["the pytest runner's listing failed: py:other: collection error"],
            ("internal fault", Err(e)) => e.lines().last() == Some("tool fault: internal; slower path: the tests run by their own tool, without Jin"),
            _ => false,
        };
        (!correct).then_some((name, actual))
    }).collect();
    assert!(results.is_empty(), "failed rows (name, actual): {results:#?}");
}

#[test]
fn stop_of_prioritizes_failed_builds() {
    let cases = [
        ("no stop", Refused::default(), None),
        ("stop", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            ..Default::default()
        }, Some("told to stop")),
        ("failed build", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }, Some("1:the build failed")),
        ("tool fault", Refused {
            stopped: Some(("py:tests".into(), "told to stop".into())),
            fatal: Some("4:x\ntool fault: internal; slower path: y".into()),
            ..Default::default()
        }, Some("told to stop")),
    ];
    let results: Vec<_> = cases.into_iter().map(|(name, refused, expected)| {
        (name, stop_of(&refused), expected.map(str::to_string))
    }).filter(|(_, actual, expected)| actual != expected).collect();
    assert!(results.is_empty(), "failed rows (name, actual, expected): {results:#?}");
}
