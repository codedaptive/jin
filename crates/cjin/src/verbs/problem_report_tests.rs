use super::problem_report::problem_report;
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{Ran, Report};
use crate::stop_line::stop_line;
use std::sync::atomic::AtomicBool;

#[test]
fn text_and_json_end_on_the_first_fault() {
    let listing = "tool fault: listing-timeout; slower path: a longer [limits] build";
    let ting = "tool fault: ting-not-ready; slower path: the same command once ready";
    let git = "tool fault: git; slower path: the same command once git answers";
    let runner = "tool fault: no-runner; slower path: a runner whose roots hold the file";
    let listing_refusal = format!("the listing of py:a passed its deadline\n{listing}");
    let ting_error = format!("4:Ting not ready, nothing run: Ting did not answer within 10 s\n{ting}");
    let git_error = format!("4:git rev-parse: failed\n{git}");
    let fault = |line: &str| ToolFault::from_text(line).unwrap();
    for (refusal, faults, error, first, named) in [
        (Some(listing_refusal.as_str()), vec![fault(listing), fault(ting)], ting_error.as_str(), listing,
         vec!["the listing of py:a passed its deadline", "Ting not ready, nothing run: Ting did not answer within 10 s", ting]),
        (Some(listing_refusal.as_str()), vec![], git_error.as_str(), listing, vec!["git rev-parse: failed", git]),
        (None, vec![fault(runner)], git_error.as_str(), runner, vec!["git rev-parse: failed", git]),
    ] {
        for json in [false, true] {
            let report = Report { refusal: refusal.map(str::to_owned), faults: faults.clone(), ..Report::default() };
            let row = format!("{refusal:?} {faults:?} {error} json={json}");
            let (text, json_fault) = match problem_report(report, error, json, true, |_, _| None) {
                Err(text) => (text, None),
                Ok(report) => (report.refusal.clone().unwrap_or_default(), report.faults.first().map(ToolFault::line)),
            };
            assert_eq!(text.lines().last(), Some(first), "{row}\n{text}");
            assert!(named.iter().all(|line| text.lines().any(|said| said == *line)), "{row}\n{text}");
            assert_eq!(json_fault.as_deref(), json.then_some(first), "{row}");
        }
    }
}

#[test]
fn a_save_that_failed_after_launch_ends_on_store_not_ready() {
    let store = "store not ready, results not kept: the store is locked";
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first";
    let stopped = cjin_runner::told_to_stop("the save");
    let plain = format!("4:{store}\n{fault}");
    let told_save = format!("4:{store}\n{stopped}\n{fault}");
    let unsaid: fn(usize, bool) -> Option<String> = |_, _| None;
    let told: fn(usize, bool) -> Option<String> = |ended, kept| stop_line(Box::leak(Box::new(AtomicBool::new(false))), ended, kept);
    let held = "cjin was told to stop: it ended 1 run and launched nothing more; what finished is not kept.".to_owned();
    for (error, findings, stop, said_stop) in [
        (&plain, vec![], unsaid, false), (&plain, vec![], told, true), (&told_save, vec![], told, true),
        (&plain, vec![held.clone()], unsaid, true),
    ] {
        for json in [false, true] {
            let report = Report { findings: findings.clone(), ..Report::default() };
            let (text, exit, json_fault) = match problem_report(report, error, json, false, stop) {
                Err(text) => (text, 4, None),
                Ok(report) => (report.text(), report.exit, serde_json::from_str::<serde_json::Value>(&report.json()).unwrap()["fault"].clone().into()),
            };
            let row = format!("{error} stop={said_stop} json={json}");
            assert_eq!(exit, 4, "{row}");
            assert_eq!(text.lines().last(), Some(fault), "{row}\n{text}");
            let saved = text.lines().position(|line| line == store || line == format!("refused: {store}"));
            let stopped = text.lines().position(|line| line.contains("cjin was told to stop:"));
            assert_eq!(stopped.is_some(), said_stop, "{row}\n{text}");
            assert!(saved.is_some() && stopped < saved, "{row}\n{text}");
            assert_eq!(stopped.map(|at| text.lines().nth(at).unwrap().ends_with("what finished is not kept.")), said_stop.then_some(true), "{row}\n{text}");
            assert!(!text.contains("saved"), "{row}\n{text}");
            assert_eq!(json_fault, json.then(|| serde_json::json!({"reason": "store-not-ready", "slower_path": "The same command once the store is ready; if it stays slow, ccjin prune first"})), "{row}");
        }
    }
}

#[test]
fn errors_respect_findings_stops_and_failed_runs() {
    let stopped = cjin_runner::told_to_stop("pytest");
    for (error, allow, failed, earlier, expected, token) in [
        ("fault", true, false, None, Err(()), "fault"),
        ("1:finding", true, false, None, Ok(1), "finding"),
        ("1:finding", false, false, None, Err(()), "finding"),
        ("3:x", true, false, None, Err(()), "x"),
        (stopped.as_str(), false, false, None, Ok(5), stopped.as_str()),
        (stopped.as_str(), false, false, Some("refused"), Err(()), "refused"),
        ("4:fault", true, true, None, Ok(1), "fault"),
    ] {
        let mut report = Report { refusal: earlier.map(str::to_owned), ..Report::default() };
        if failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), why_error: String::new(), reason: None, seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        let row = format!("{error} allow={allow} failed={failed} earlier={earlier:?}");
        let result = problem_report(report, error, false, allow, |_, _| None);
        assert_eq!(result.as_ref().map(|r| r.exit).map_err(|_| ()), expected, "{row}");
        match result {
            Err(message) => assert!(message.lines().any(|line| line == token), "{row}"),
            Ok(report) if failed => assert_eq!(
                report.refusal.as_deref().and_then(|s| s.lines().next()), Some(token), "{row}"
            ),
            Ok(report) => assert_eq!(report.findings.first().map(String::as_str), Some(token), "{row}"),
        }
    }
}
