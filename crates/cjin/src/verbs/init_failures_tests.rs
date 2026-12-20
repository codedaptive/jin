use super::init_failures::init_failures;
use cjin_cases::{RunnerConfig, TestRoot};
use cjin_discovery::Refused;

const FAULT: &str = "/nonexistent/python3 is not installed\ntool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";
const O: &str = "the pytest runner's listing failed: py:other: collection error";
const T: &str = "the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed";
const LINE: &str = "tool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";
const F: &str = "4:the cargo listing broke\ntool fault: tool-failed; slower path: cargo metadata run by hand until it answers, then the same command";
const FL: &str = "a runner's listing failed: the cargo listing broke";
const LINE2: &str = "tool fault: tool-failed; slower path: cargo metadata run by hand until it answers, then the same command";

fn runners() -> Vec<RunnerConfig> {
    vec![RunnerConfig {
        name: "py".into(),
        kind: "pytest".into(),
        roots: vec![TestRoot::from("tests"), TestRoot::from("other")],
        program: None,
    }]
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
        ("longer root's message", Refused {
            failed: vec!["py:tests".into()],
            messages: vec!["py:tests_slow: not mine".into(), "py:tests: mine".into()],
            ..Default::default()
        }),
        ("internal fault", Refused {
            failed: vec!["py:tests".into()],
            faulted: vec![("py:tests".into(), "it broke".into())],
            ..Default::default()
        }),
        ("fault first", Refused {
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            messages: vec!["py:other: collection error".into()],
            ..Default::default()
        }),
        ("collection error first", Refused {
            failed: vec!["py:other".into(), "py:tests".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            messages: vec!["py:other: collection error".into()],
            ..Default::default()
        }),
        ("failed build outranks", Refused {
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            messages: vec!["py:other: 1:the build failed".into()],
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }),
        ("lone fatal fault", Refused {
            fatal: Some(F.into()),
            failed: vec!["py:other".into()],
            messages: vec!["py:other: the cargo listing broke".into()],
            ..Default::default()
        }),
        ("lone failed build", Refused {
            fatal: Some("1:error[E0308]: mismatched types".into()),
            failed: vec!["py:other".into()],
            messages: vec!["py:other: 1:error[E0308]: mismatched types".into()],
            ..Default::default()
        }),
    ];
    let results: Vec<_> = cases.into_iter().filter_map(|(name, refused)| {
        let actual = init_failures(&runners(), &refused);
        let correct = match (name, &actual) {
            ("tool fault", Err(e)) => e.starts_with("4:")
                && e.lines().last() == Some("tool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command")
                && e.contains("the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed")
                && e.matches("tool fault:").count() == 1,
            ("collection error", Ok(lines)) => lines == &["the pytest runner's listing failed: py:other: collection error"],
            ("longer root's message", Ok(lines)) => lines == &["the pytest runner's listing failed: py:tests: mine"],
            ("internal fault", Err(e)) => e.lines().last() == Some("tool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ("fault first", Err(e)) => e.starts_with("4:")
                && e.lines().last() == Some("tool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command")
                && e.contains("the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed")
                && e.contains("the pytest runner's listing failed: py:other: collection error")
                && e.matches("tool fault:").count() == 1,
            ("collection error first", Err(e)) => e == &format!("4:{O}\n{T}\n{LINE}"),
            ("failed build outranks", Err(e)) => e == &format!("1:{T}\nthe build failed"),
            ("lone fatal fault", Err(e)) => e == &format!("4:{FL}\n{LINE2}"),
            ("lone failed build", Err(e)) => e == "1:error[E0308]: mismatched types",
            _ => false,
        };
        (!correct).then_some((name, actual))
    }).collect();
    assert!(results.is_empty(), "failed rows (name, actual): {results:#?}");
}

#[test]
fn init_failures_exits_1_on_a_failed_build_and_4_on_a_fault() {
    let cases = [
        ("lone failed build", Refused {
            fatal: Some("1:error[E0308]: mismatched types".into()),
            failed: vec!["py:other".into()],
            messages: vec!["py:other: 1:error[E0308]: mismatched types".into()],
            ..Default::default()
        }, 1),
        ("lone fatal fault", Refused {
            fatal: Some(F.into()),
            failed: vec!["py:other".into()],
            messages: vec!["py:other: the cargo listing broke".into()],
            ..Default::default()
        }, 4),
        ("collection error first", Refused {
            failed: vec!["py:other".into(), "py:tests".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            messages: vec!["py:other: collection error".into()],
            ..Default::default()
        }, 4),
    ];
    let results: Vec<_> = cases.into_iter().filter_map(|(name, refused, expected)| {
        let actual = init_failures(&runners(), &refused);
        let exit = actual.as_ref().err().map(|error| crate::error_exit::error_exit(error, true).0);
        (exit != Some(expected)).then_some((name, actual, exit, expected))
    }).collect();
    assert!(results.is_empty(), "failed rows (name, result, exit, expected): {results:#?}");
}
