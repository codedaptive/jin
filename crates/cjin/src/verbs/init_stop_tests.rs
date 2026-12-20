use super::init_stop::init_stop;
use cjin_cases::{RunnerConfig, TestRoot};
use cjin_discovery::Refused;

const FAULT: &str = "/nonexistent/python3 is not installed\ntool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";
const T: &str = "the pytest runner's listing failed: py:tests: /nonexistent/python3 is not installed";
const LINE: &str = "tool fault: tool-missing; slower path: /nonexistent/python3 installed, then the same command";
const F: &str = "4:the cargo listing broke\ntool fault: tool-failed; slower path: cargo metadata run by hand until it answers, then the same command";
const FL: &str = "a runner's listing failed: the cargo listing broke";
const LINE2: &str = "tool fault: tool-failed; slower path: cargo metadata run by hand until it answers, then the same command";
const B: &str = "listing was stopped at the bound --within gave this invocation before 1 root was listed: py:other; it is listed on the next call.";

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
    let told = cjin_runner::told_to_stop("py:other listing");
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
        }, Some("4:a runner's listing failed: x\ntold to stop\ntool fault: internal; slower path: y".to_string())),
        ("told stop after a fatal fault", Refused {
            stopped: Some(("py:other".into(), cjin_runner::told_to_stop("py:other listing"))),
            fatal: Some(F.into()),
            ..Default::default()
        }, Some(format!("4:{FL}\n{LINE2}"))),
        ("bound stop after a fatal fault and a tool-fault root", Refused {
            stopped: Some(("py:other".into(), B.into())),
            fatal: Some(F.into()),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }, Some(format!("4:{FL}\n{T}\n{B}\n{LINE2}"))),
        ("told stop after a tool fault", Refused {
            stopped: Some(("py:other".into(), cjin_runner::told_to_stop("py:other listing"))),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }, Some(format!("4:{T}\n{LINE}"))),
        ("bound stop after a tool fault", Refused {
            stopped: Some(("py:other".into(), B.into())),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }, Some(format!("4:{T}\n{B}\n{LINE}"))),
        ("told stop after a collection error", Refused {
            stopped: Some(("py:other".into(), told.clone())),
            failed: vec!["py:tests".into(), "py:other".into()],
            messages: vec!["py:tests: collection error".into(), format!("py:other: {told}")],
            ..Default::default()
        }, Some(format!("the pytest runner's listing failed: py:tests: collection error\n{told}"))),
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

#[test]
fn init_stop_after_a_tool_fault_exits_4() {
    let told = cjin_runner::told_to_stop("py:other listing");
    let cases = [
        ("told", Refused {
            stopped: Some(("py:other".into(), told.clone())),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }, 4, LINE.to_string()),
        ("bound", Refused {
            stopped: Some(("py:other".into(), B.into())),
            failed: vec!["py:tests".into(), "py:other".into()],
            faulted: vec![("py:tests".into(), FAULT.into())],
            ..Default::default()
        }, 4, LINE.to_string()),
        ("told stop after a fatal fault", Refused {
            stopped: Some(("py:other".into(), told.clone())),
            fatal: Some(F.into()),
            ..Default::default()
        }, 4, LINE2.to_string()),
        ("failed build", Refused {
            stopped: Some(("py:other".into(), told.clone())),
            fatal: Some("1:the build failed".into()),
            ..Default::default()
        }, 1, "the build failed".to_string()),
        ("told stop after a collection error", Refused {
            stopped: Some(("py:other".into(), told.clone())),
            failed: vec!["py:tests".into(), "py:other".into()],
            messages: vec!["py:tests: collection error".into(), format!("py:other: {told}")],
            ..Default::default()
        }, 5, told),
    ];
    let results: Vec<_> = cases.into_iter().filter_map(|(name, refused, expected, last_line)| {
        let result = init_stop(&runners(), &refused).expect("stop produces an error");
        let (exit, message, _) = crate::error_exit::error_exit(&result, true);
        (exit != expected || message.lines().last() != Some(last_line.as_str()))
            .then_some((name, exit, message, expected, last_line))
    }).collect();
    assert!(results.is_empty(), "failed rows (name, exit, message, expected, last line): {results:#?}");
}
