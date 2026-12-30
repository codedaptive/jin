// codechi:test zut
use super::problem_report::problem_report;
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{LateFault, Ran, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

const PYTEST_STOPPED: &str = "pytest was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

fn failed(text: &str) -> RunFault {
    RunFault::Failed(text.to_owned())
}

fn told(text: &str) -> RunFault {
    RunFault::Stopped(StopKind::Ended, text.to_owned())
}

#[test]
fn tool_fault_text_keeps_feedback_before_ending() {
    for (row, ending) in [("told stop", "Jin was told to stop; 1 run ended.")] {
        let report = Report {
            findings: vec!["plain finding".into(), ending.into()],
            feedback: vec![cjin_report::Feedback {
                kind: "slow".into(), tests: vec!["py:t".into()], nature: "1 test took over 5 s.".into(),
                recommendation: None,
            }],
            ..Report::default()
        };
        let text = problem_report(
            report, &failed("4:tool fault: git; slower path: g"), false, false, 0,
            &|_| None, &|| None, &|_| None, &|_| {},
        ).err().unwrap();
        let lines: Vec<_> = text.lines().collect();
        let feedback = lines.iter().position(|line| *line == "inefficient tests detected: 1 test took over 5 s.").unwrap();
        let stop = lines.iter().position(|line| line.ends_with(ending)).unwrap();
        assert!(feedback < stop, "{row}: {text}");
        assert_eq!(lines.last(), Some(&"cjin: tool fault: git; slower path: g"), "{row}: {text}");
        assert!(lines.iter().position(|line| line.contains("plain finding")).unwrap() < feedback, "{row}: {text}");
    }
}

#[test]
fn exit_4_text_lists_findings_in_json_order_before_the_ending() {
    for (row, expected) in [
        ("different findings", ["first plain finding", "second plain finding"]),
        ("distinct unread records with identical findings", [
            "py:t: a stored record cannot be read (damaged); it is missing, so py:t is not proven.",
            "py:t: a stored record cannot be read (damaged); it is missing, so py:t is not proven.",
        ]),
    ] {
        let report = || Report {
            findings: expected.into_iter().map(String::from).chain(["Jin was told to stop; 1 run ended.".into()]).collect(),
            feedback: vec![cjin_report::Feedback {
                kind: "slow".into(), tests: vec!["py:t".into()], nature: "1 test took over 5 s.".into(), recommendation: None,
            }],
            ..Report::default()
        };
        let error = failed("4:tool fault: git; slower path: g");
        let text = problem_report(report(), &error, false, false, 0, &|_| None, &|| None, &|_| None, &|_| {}).err().unwrap();
        let json_report = problem_report(report(), &error, true, false, 0, &|_| None, &|| None, &|_| None, &|_| {}).ok().unwrap();
        let json: serde_json::Value = serde_json::from_str(&json_report.json()).unwrap();
        let json_findings: Vec<_> = json["findings"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert!(json_findings.starts_with(&expected), "{row}: {json}");
        let lines: Vec<_> = text.lines().collect();
        let text_findings: Vec<_> = lines.iter().filter_map(|line| line.strip_prefix("finding: ")).collect();
        assert_eq!(text_findings, expected, "{row}: {text}");
        let last_finding = lines.iter().rposition(|line| line.starts_with("finding: ")).unwrap();
        let feedback = lines.iter().position(|line| *line == "inefficient tests detected: 1 test took over 5 s.").unwrap();
        let ending = lines.iter().position(|line| line.ends_with("Jin was told to stop; 1 run ended.")).unwrap();
        assert!(last_finding < feedback && feedback < ending, "{row}: {text}");
        assert_eq!(json["feedback"].as_array().unwrap().len(), 1, "{row}");
        assert_eq!(lines.last(), Some(&"cjin: tool fault: git; slower path: g"), "{row}: {text}");
    }
}

#[test]
fn full_run_reason_is_said_once_in_text_and_json() {
    let words: Vec<String> = ["--level", "zut", "--full", "--because", "reason here"].map(String::from).into();
    let args = crate::prove::ProveArgs::parse(&words).unwrap();
    let report = || {
        let mut report = Report { findings: vec!["plain finding".into()], ..Report::default() };
        crate::prove::full_reason(&args, &mut report);
        report
    };
    let error = failed("4:tool fault: git; slower path: g");
    let text = problem_report(report(), &error, false, false, 0, &|_| None, &|| None, &|_| None, &|_| {}).err().unwrap();
    let lines: Vec<_> = text.lines().collect();
    let said: Vec<_> = lines.iter().enumerate().filter(|(_, line)| **line == "finding: full run: reason here").map(|(at, _)| at).collect();
    assert_eq!(said.len(), 1, "{text}");
    assert!(said[0] < lines.len() - 1, "{text}");
    assert_eq!(lines.last(), Some(&"cjin: tool fault: git; slower path: g"), "{text}");
    let json_report = problem_report(report(), &error, true, false, 0, &|_| None, &|| None, &|_| None, &|_| {}).ok().unwrap();
    let json: serde_json::Value = serde_json::from_str(&json_report.json()).unwrap();
    let findings = json["findings"].as_array().unwrap();
    assert_eq!(findings.iter().filter(|v| *v == "full run: reason here").count(), 1, "{json}");
}

#[test]
fn reports_faults_met_before_and_after_the_stop() {
    for (row, error, late, expected, reason, late_finding, same_as_no_fault) in [
        ("unnamed prune stop after a fault", told(""), false, vec!["cjin: tool fault: git; slower path: g"], "git", false, false),
        (
            "told stop with saved work and an early git fault", told(PYTEST_STOPPED), false,
            vec!["pytest was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", "cjin: tool fault: git; slower path: g"], "git", false, false,
        ),
        (
            "internal error with an early fault met before", failed("4:boom\ntool fault: internal; slower path: the tests run by their own tool, without Jin"), false,
            vec!["boom", "tool fault: internal; slower path: the tests run by their own tool, without Jin", "cjin: tool fault: git; slower path: g"], "git", false, false,
        ),
        (
            "no-progress with a late fault", failed("4:1 test run was started, but no test result was saved before the bound passed.\ntool fault: no-progress; slower path: a longer --within, or none"), true,
            vec!["1 test run was started, but no test result was saved before the bound passed.", "tool fault: git; slower path: g", "cjin: tool fault: no-progress; slower path: a longer --within, or none"], "no-progress", true, false,
        ),
        (
            "a fault already in the error is not named twice", failed("4:x\ntool fault: git; slower path: g"), false,
            vec!["x", "cjin: tool fault: git; slower path: g"], "git", false, false,
        ),
        (
            "a late fault the error already names is not named twice", failed("4:x\ntool fault: git; slower path: g"), true,
            vec!["x", "cjin: tool fault: git; slower path: g"], "git", false, true,
        ),
    ] {
        for json in [false, true] {
            let mut report = Report::default();
            if late {
                report.add_late_fault(LateFault { fault: ToolFault::new("git", "g"), met: Instant::now() });
            } else {
                report.add_fault(ToolFault::new("git", "g"));
            }
            let result = problem_report(report, &error, json, false, 0, &|_| None, &|| None, &|_| None, &|_| {});
            if json {
                let report = result.unwrap_or_else(|message| panic!("{row}: {message}"));
                assert_eq!(report.exit, 4, "{row}");
                let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
                assert_eq!(value["fault"]["reason"], reason, "{row}");
                assert_eq!(report.findings.iter().any(|line| line == "tool fault: git; slower path: g"), late_finding, "{row}");
                if same_as_no_fault {
                    assert_eq!(value["fault"], serde_json::json!({"reason": "git", "slower_path": "g"}), "{row}");
                    let no_fault = problem_report(Report::default(), &error, true, false, 0, &|_| None, &|| None, &|_| None, &|_| {})
                        .unwrap_or_else(|message| panic!("{row}: {message}"));
                    let no_fault_value: serde_json::Value = serde_json::from_str(&no_fault.json()).unwrap();
                    assert_eq!(value["fault"], no_fault_value["fault"], "{row}");
                    assert_eq!(value["refusal"], no_fault_value["refusal"], "{row}");
                    assert_eq!(report.findings, no_fault.findings, "{row}");
                }
            } else {
                let text = result.err().unwrap_or_else(|| panic!("{row}: expected text error"));
                assert_eq!(text.lines().collect::<Vec<_>>(), expected, "{row}");
            }
        }
    }
}

#[test]
fn log_failure_precedes_the_unprefixed_cause_in_the_exit_4_ending() {
    let mut earlier_fault = Report::default();
    earlier_fault.add_fault(ToolFault::new("git", "g"));
    let held_stop = Report {
        held_endings: vec![(0, "Jin was told to stop; 1 run ended.".into())],
        feedback: vec![cjin_report::Feedback {
            kind: "slow".into(), tests: vec!["py:t".into()], nature: "1 test took over 5 s.".into(),
            recommendation: None,
        }],
        ..Report::default()
    };
    for (row, report, error, diagnostic, expected) in [
        (
            "earlier fault",
            earlier_fault,
            "4:boom\ntool fault: internal; slower path: the tests run by their own tool, without Jin",
            "LOG",
            vec!["LOG", "boom", "tool fault: internal; slower path: the tests run by their own tool, without Jin", "cjin: tool fault: git; slower path: g"],
        ),
        (
            "feedback and held told stop",
            held_stop,
            "4:tool fault: git; slower path: g",
            "fault log: could not write",
            vec!["inefficient tests detected: 1 test took over 5 s.", "fault log: could not write", "Jin was told to stop; 1 run ended.", "cjin: tool fault: git; slower path: g"],
        ),
    ] {
        let seen = std::cell::Cell::new(false);
        let log = |text: &str| {
            seen.set(text.lines().last() == Some("cjin: tool fault: git; slower path: g"));
            Some(diagnostic.to_owned())
        };
        let text = problem_report(report, &failed(error), false, false, 0, &|_| None, &|| None, &log, &|_| {})
            .err().expect("text mode must return an error");
        assert_eq!(text.lines().collect::<Vec<_>>(), expected, "{row}: {text}");
        assert!(seen.get(), "{row}");
    }
}

#[test]
fn errors_respect_findings_stops_and_failed_runs() {
    let stopped = told(PYTEST_STOPPED);
    let bound = "py:t was stopped at the bound --within gave this invocation after 20.0 s";
    let unsaved = told(&format!("4:{PYTEST_STOPPED}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p"));
    let missing = "tool fault: test-file-missing; slower path: The same command: the next listing drops a deleted file; if it repeats, report it";
    let missing_said = format!("cjin: {missing}");
    let rows = [
        (failed("fault"), true, false, None, false, false, false, Err(()), "fault"),
        (failed("1:finding"), true, false, None, false, false, false, Ok(1), "finding"),
        (failed("1:finding"), false, false, None, false, false, false, Err(()), "finding"),
        (failed("3:x"), true, false, None, false, false, false, Err(()), "x"),
        (stopped.clone(), false, false, None, false, false, false, Ok(5), PYTEST_STOPPED),
        (stopped.clone(), false, false, None, true, false, false, Ok(5), PYTEST_STOPPED),
        (stopped.clone(), false, false, Some("refused"), false, false, false, Err(()), "refused"),
        (told(""), false, false, Some("4:tool fault: git; slower path: g"), false, false, true, Ok(4), "tool fault: git; slower path: g"),
        (unsaved.clone(), false, false, None, false, false, false, Err(()), "cjin: tool fault: store-not-ready; slower path: p"),
        (failed("4:fault"), true, true, None, false, false, false, Ok(1), "fault"),
        (stopped.clone(), false, false, None, false, true, true, Ok(4), PYTEST_STOPPED),
        (stopped.clone(), false, false, None, false, true, false, Err(()), PYTEST_STOPPED),
        (RunFault::Stopped(StopKind::Bound, bound.to_owned()), false, false, None, false, false, false, Ok(5), bound),
    ].into_iter().map(|(error, allow, run_failed, earlier, gone_around, pending_fault, json, expected, token)|
        (error, allow, run_failed, earlier, gone_around, pending_fault, json, expected, token, false)
    ).chain([(told("forget stopped"), false, false, None, false, false, false, Ok(5), "forget stopped", true)]);
    for (error, allow, run_failed, earlier, gone_around, pending_fault, json, expected, token, forget_before_clear) in rows {
        let mut report = Report { refusal: earlier.map(str::to_owned), ..Report::default() };
        if gone_around {
            report.add_slower_path(cjin_report::SlowerReason::TingNotReady, std::time::Duration::ZERO);
            report.findings.push("Ting not ready".into());
        }
        if pending_fault {
            report.faults.push(cjin_cases::ToolFault::test_file_missing());
        }
        if run_failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), reason: None, why_error: String::new(), seconds: Some(0.0), result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            });
        }
        let row = format!("{error:?} allow={allow} failed={run_failed} earlier={earlier:?} gone_around={gone_around} pending_fault={pending_fault} json={json}");
        let said = |ended| if forget_before_clear {
            crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended)
        } else {
            None
        };
        let result = problem_report(report, &error, json, allow, usize::from(forget_before_clear), &said, &|| None, &|_| None, &|_| {});
        assert_eq!(result.as_ref().map(|r| r.exit).map_err(|_| ()), expected, "{row}");
        if forget_before_clear {
            let text = result.as_ref().unwrap().text();
            assert_eq!(text.lines().last(), Some("Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command."), "{row}: {text}");
            assert!(!text.contains("not kept"), "{row}: {text}");
        }
        if pending_fault && json {
            let report = result.as_ref().unwrap();
            assert_eq!(report.faults, [cjin_cases::ToolFault::test_file_missing()], "{row}");
            assert_eq!(report.text().lines().last(), Some(missing), "{row}");
        } else if error == stopped && earlier.is_none() && !run_failed && !pending_fault {
            let report = result.as_ref().unwrap();
            assert!(report.faults.is_empty(), "{row}");
            if gone_around {
                assert_eq!(report.findings.first().map(String::as_str), Some("Ting not ready"), "{row}");
            }
        }
        match result {
            Err(message) if pending_fault => {
                assert_eq!(message.lines().collect::<Vec<_>>(), [token, missing_said.as_str()], "{row}");
            }
            Err(message) => {
                assert!(message.lines().any(|line| line == token), "{row}");
                let ending = if error == unsaved {
                    "cjin: tool fault: store-not-ready; slower path: p"
                } else {
                    "cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin"
                };
                assert_eq!(message.lines().last(), Some(ending), "{row}");
            }
            Ok(_) if pending_fault => (),
            Ok(report) if earlier.is_some() => assert_eq!(report.refusal.as_deref(), Some(token), "{row}"),
            Ok(report) if run_failed => assert_eq!(
                report.refusal.as_deref().and_then(|s| s.lines().next()), Some(token), "{row}"
            ),
            Ok(report) if report.exit == 1 => assert_eq!(report.stop_line.as_deref(), Some(token), "{row}"),
            Ok(report) => assert_eq!(report.findings.last().map(String::as_str), Some(token), "{row}"),
        }
    }
    let mut stop_failures = Vec::new();
    for (row, json) in [("text", false), ("json", true)] {
        let checked = std::panic::catch_unwind(|| {
        let report = Report {
            stop_kind: [cjin_report::StopKind::Told].into(),
            findings: vec![
                "the bound passed; tests left: py:b (1); 0 test runs started".into(),
                "Jin was told to stop; it ended 0 runs and launched nothing more.".into(),
            ],
            ..Report::default()
        };
        let report = problem_report(
            report, &failed("1:Listing py:a failed: ImportError a"), json, true, 0,
            &|_| Some("Jin was told to stop; it ended 0 runs and launched nothing more.".into()), &|| None, &|_| None, &|_| {},
        ).unwrap_or_else(|message| panic!("{row}: {message}"));
        assert_eq!(report.exit, 1, "{row}");
        assert!(!report.stop_kind.contains(&cjin_report::StopKind::Bound), "{row}");
        assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{row}");
        assert!(!report.refusal.as_deref().unwrap_or_default().contains("no-progress"), "{row}");
        let text = report.text();
        assert!(!text.contains("no-progress"), "{row}: {text}");
        assert!(!text.contains("Repeat the same command."), "{row}: {text}");
        assert!(text.find("the bound passed").unwrap() < text.find("Jin was told to stop;").unwrap(), "{row}: {text}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
            assert_eq!(value["exit"], 1, "{row}");
            assert!(!value.to_string().contains("no-progress"), "{row}: {value}");
            assert_eq!(value["findings"][0], "the bound passed; tests left: py:b (1); 0 test runs started", "{row}");
            assert_eq!(value["findings"][1], "Jin was told to stop; it ended 0 runs and launched nothing more.", "{row}");
            assert_eq!(value["stop_line"], "Listing py:a failed: ImportError a", "{row}: {value}");
        }
        assert_eq!(text.lines().last(), Some("Listing py:a failed: ImportError a"), "{row}: {text}");
        });
        if checked.is_err() { stop_failures.push(row); }
    }
    assert!(stop_failures.is_empty(), "failed stop rows: {stop_failures:?}");
}

#[test]
fn a_save_that_failed_after_launch_ends_on_store_not_ready() {
    let store = "store not ready, results not kept: the store is locked";
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let stopped = "the save was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    for (error, ended, stop_line) in [
        (failed(&format!("4:{store}\n{fault}")), 0, "Jin was told to stop; it ended 0 runs and launched nothing more."),
        (told(&format!("4:{store}\n{stopped}\n{fault}")), 1, "Jin was told to stop; it ended 1 run and launched nothing more."),
    ] {
        for json in [false, true] {
            let row = format!("{error:?} json={json}");
            let stop = |ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
            let text = if json {
                let report = problem_report(Report::default(), &error, true, false, ended, &stop, &|| None, &|_| None, &|_| {}).unwrap();
                assert_eq!(report.exit, 4, "{row}");
                let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
                assert_eq!(value["exit"], 4, "{row}");
                assert_eq!(value["fault"], serde_json::json!({
                    "reason": "store-not-ready",
                    "slower_path": "The same command once the store is ready; if it stays slow, cjin prune first"
                }), "{row}");
                report.text()
            } else {
                problem_report(Report::default(), &error, false, false, ended, &stop, &|| None, &|_| None, &|_| {}).err().expect("text mode must return an error")
            };
            if json {
                assert_eq!(text.lines().last(), Some("tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{row}\n{text}");
                assert!(text.lines().any(|line| line == format!("refused: {stop_line}")), "{row}\n{text}");
                let unstopped = problem_report(Report::default(), &error, true, false, ended, &|_| None, &|| None, &|_| None, &|_| {}).unwrap().text();
                assert!(unstopped.lines().any(|line| line == "refused: store not ready, results not kept: the store is locked"), "{row}\n{unstopped}");
            } else {
                assert_eq!(text.lines().last(), Some("cjin: tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{row}\n{text}");
                assert_eq!(text.lines().next(), Some(stop_line), "{row}\n{text}");
            }
            assert!(text.lines().any(|line| line == "store not ready, results not kept: the store is locked"), "{row}\n{text}");
            assert!(!text.lines().any(|line| line.contains("saved")), "{row}\n{text}");
        }
    }
}

#[test]
fn a_default_base_line_comes_just_before_the_fault_line() {
    let fork = "no upstream: taken against the fork point from develop (f0rk01); give --base <rev> to take another";
    let fault = "tool fault: git; slower path: the same command once git answers";
    for (name, error, want) in [
        (
            "cause then fault",
            failed(&format!("4:git rev-parse HEAD: failed\n{fault}")),
            vec!["git rev-parse HEAD: failed", "no upstream: taken against the fork point from develop (f0rk01); give --base <rev> to take another", "cjin: tool fault: git; slower path: the same command once git answers"],
        ),
        ("fault alone", failed(&format!("4:{fault}")), vec!["no upstream: taken against the fork point from develop (f0rk01); give --base <rev> to take another", "cjin: tool fault: git; slower path: the same command once git answers"]),
    ] {
        let report = Report { default_base: Some(fork.into()), ..Report::default() };
        let Err(text) = problem_report(report, &error, false, true, 0, &|_| None, &|| None, &|_| None, &|_| {}) else { panic!("{name}: text gave a report") };
        assert_eq!(text.lines().collect::<Vec<_>>(), want, "{name}");
        let report = Report { default_base: Some(fork.into()), ..Report::default() };
        let json: serde_json::Value = serde_json::from_str(&problem_report(report, &error, true, true, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap().json()).unwrap();
        assert_eq!(json["default_base"], fork, "{name}");
    }
}

#[test]
fn an_exit_1_text_names_each_fault_once() {
    let git = "tool fault: git; slower path: the same command once git answers";
    let internal = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
    let missing = "tool fault: test-file-missing; slower path: The same command: the next listing drops a deleted file; if it repeats, report it";
    for (error, expected) in [
        (failed(&format!("4:git rev-parse failed\n{git}")), [git, missing]),
        (failed("4:x"), [internal, missing]),
    ] {
        let report = Report {
            faults: vec![cjin_cases::ToolFault::test_file_missing()],
            ran: vec![Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), reason: None, why_error: String::new(), seconds: Some(0.0), result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            }],
            ..Report::default()
        };
        let report = problem_report(report, &error, false, true, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap_or_else(|message| panic!("{error:?}: {message}"));
        assert_eq!(report.exit, 1, "{error:?}");
        let text = report.text();
        assert_eq!(text.lines().filter(|line| line.starts_with("tool fault: ")).collect::<Vec<_>>(), expected, "{error:?}: {text}");
    }
}

#[test]
fn ting_stop_outranks_and_keeps_the_fault() {
    let report = Report {
        stop_line: Some("cargo:crates/a: cargo test --list failed: error[E0425]: cannot find value `x`".into()),
        stop_kind: [cjin_report::StopKind::Listing].into(),
        faults: vec![cjin_cases::ToolFault::new("ting-not-ready", "the same command once ready")],
        ..Report::default()
    };
    let report = problem_report(report, &failed("1:Ting not ready, nothing run: index stale"), false, true, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap();
    assert_eq!(report.exit, 1);
    assert_eq!(report.stop_line.as_deref(), Some("cargo:crates/a: cargo test --list failed: error[E0425]: cannot find value `x`"));
    assert_eq!(report.faults, [cjin_cases::ToolFault::new("ting-not-ready", "the same command once ready")]);
    let text = report.text();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.last(), Some(&"cargo:crates/a: cargo test --list failed: error[E0425]: cannot find value `x`"));
    assert!(lines[..lines.len() - 1].contains(&"finding: Ting not ready, nothing run: index stale"), "{text}");
}

#[test]
fn ting_not_ready_with_nothing_run_exits_4_as_its_fault() {
    for json in [false, true] {
        let report = Report {
            faults: vec![cjin_cases::ToolFault::new("ting-not-ready", "The same command once Ting is ready")],
            ..Report::default()
        };
        let error = failed("4:Ting not ready, nothing run: Ting's index is stale: 2 files\ntool fault: ting-not-ready; slower path: The same command once Ting is ready");
        let result = problem_report(report, &error, json, true, 0, &|_| None, &|| None, &|_| None, &|_| {});
        if json {
            let report = result.unwrap();
            assert_eq!(report.exit, 4, "json={json}");
            let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
            assert_eq!(value["fault"]["reason"], "ting-not-ready", "json={json}");
        } else {
            let text = result.err().expect("text mode must return an error");
            assert_eq!(text.lines().next(), Some("Ting not ready, nothing run: Ting's index is stale: 2 files"), "json={json}");
            assert_eq!(text.lines().last(), Some("cjin: tool fault: ting-not-ready; slower path: The same command once Ting is ready"), "json={json}");
            assert!(!text.lines().any(|line| line.contains("internal")), "json={json}: {text}");
        }
    }
}

#[test]
fn a_store_fault_core_handed_back_makes_the_told_line_not_kept() {
    let not_kept = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    let failure = "py:test_a.py::test_a failed";
    for (row, run_failed, json) in [("failed run json", true, true), ("failed run text", true, false), ("earlier fault", false, false)] {
        let mut report = Report {
            faults: vec![cjin_cases::ToolFault::new(cjin_cases::STORE_NOT_READY, "The same command once the store is ready; if it stays slow, cjin prune first")],
            stop_kept: None,
            ..Report::default()
        };
        if run_failed {
            report.stop_line = Some(failure.into());
            report.stop_kind.insert(cjin_report::StopKind::Failed);
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), reason: None, why_error: String::new(), seconds: Some(0.0), result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            });
        }
        let error = if run_failed {
            told(PYTEST_STOPPED)
        } else {
            told(&format!("4:{PYTEST_STOPPED}\ngit rev-parse failed\ntool fault: git; slower path: retry git"))
        };
        let said = |ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
        let result = problem_report(report, &error, json, true, 1, &said, &|| None, &|_| None, &|_| {});
        if run_failed && json {
            let report = result.unwrap();
            assert_eq!(report.exit, 1, "{row}");
            let shown: Vec<_> = report.shown_findings().collect();
            assert!(shown.iter().any(|line| *line == not_kept), "{row}: {shown:?}");
            assert!(!shown.iter().any(|line| line.contains("saved")), "{row}: {shown:?}");
        } else if run_failed {
            let report = result.unwrap_or_else(|text| panic!("{row}: exit 1 gave text {text}"));
            assert_eq!(report.exit, 1, "{row}");
            let shown: Vec<_> = report.shown_findings().collect();
            assert!(shown.iter().any(|line| *line == not_kept), "{row}: {shown:?}");
            let text = report.text();
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines.last(), Some(&failure), "{row}: {text}");
            let told_at = lines.iter().position(|line| line.strip_prefix("finding: ").unwrap_or(line) == not_kept);
            assert!(told_at.is_some_and(|at| at < lines.len() - 1), "{row}: {text}");
            assert!(!text.contains("is saved"), "{row}: {text}");
        } else {
            let text = result.err().expect("text mode must return an error");
            assert!(text.lines().any(|line| line == "Jin was told to stop; it ended 1 run and launched nothing more."), "{row}: {text}");
            assert!(!text.lines().any(|line| line.contains("What finished")), "{row}: {text}");
            assert!(text.lines().last().is_some_and(|line| line.starts_with("cjin: tool fault: ")), "{row}: {text}");
        }
    }
}

#[test]
fn store_fault_is_named_before_the_ting_stop() {
    let error = concat!(
        "1:store refused save_inventory\n",
        "tool fault: internal; slower path: the tests run by their own tool, without Jin\n",
        "Ting not ready, nothing run: index stale",
    );
    let report = problem_report(Report::default(), &failed(error), false, true, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap();
    assert_eq!(report.exit, 1);
    assert_eq!(report.findings, ["store refused save_inventory", "Ting not ready, nothing run: index stale"]);
    assert_eq!(report.faults, [cjin_cases::ToolFault::new("internal", "the tests run by their own tool, without Jin")]);
}

#[test]
fn a_read_only_refusal_from_core_exits_4_internal() {
    let refusal = cjin_store::ReadOnlyRefusal::new("save_inventory").to_string();
    for error in [refusal.clone(), format!("4:{refusal}")] {
        let Err(text) = problem_report(Report::default(), &failed(&error), false, true, 0, &|_| None, &|| None, &|_| None, &|_| {}) else { panic!("{error}: text gave a report") };
        assert_eq!(text.lines().last(), Some("cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin"), "{error}");
        assert_eq!(text.lines().next(), Some("store opened read-only, write refused: save_inventory"), "{error}");
        let report = problem_report(Report::default(), &failed(&error), true, true, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap();
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["exit"], 4, "{error}");
        assert_eq!(json["fault"]["reason"], "internal", "{error}");
    }
}

#[test]
fn a_text_refusal_names_the_told_and_stop_lines_once_before_the_fault() {
    let core = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    let unkept = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    let refused = "a write reached a store Jin opened read-only and the store refused it (save_inventory).";
    let internal = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
    let internal_said = "cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin";
    let error = failed(&format!("4:{refused}\n{internal}"));
    let said = failed(&format!("4:{core}\n{refused}\n{internal}"));
    let stopped = "py:z/test_b.py::test_b was stopped at the bound --within gave this invocation after 20.0 s";
    let stopped_found = "finding: py:z/test_b.py::test_b was stopped at the bound --within gave this invocation after 20.0 s";
    let bound = "the bound passed; tests left: py:z/test_b.py::test_b (1). What finished is not kept.";
    let told3 = "Jin was told to stop; it ended 3 runs and launched nothing more.";
    let malformed = "Jin was told to stop; it ended early.";
    let mut failures = Vec::new();
    for (row, findings, stop_line, error, expected) in [
        ("core's line", vec![], Some(core), &error, vec![core, refused, internal_said]),
        ("cli's line", vec![unkept], None, &error, vec![unkept, refused, internal_said]),
        ("both", vec![unkept], Some(core), &error, vec![core, refused, internal_said]),
        ("core and cli in findings", vec![core, unkept], None, &error, vec![core, refused, internal_said]),
        ("core's line already in the error", vec![unkept], Some(core), &said, vec![core, refused, internal_said]),
        ("ordinary findings", vec![stopped, bound], None, &error, vec![stopped_found, bound, refused, internal_said]),
        ("findings and core told", vec![stopped, bound], Some(core), &error, vec![stopped_found, bound, core, refused, internal_said]),
        ("cli told among findings", vec![stopped, unkept, bound], None, &error, vec![stopped_found, unkept, bound, refused, internal_said]),
        ("bound line before an ordinary finding", vec![bound, stopped], None, &error, vec![bound, stopped_found, refused, internal_said]),
        ("cli's line at another count", vec![told3], Some(core), &error, vec![core, refused, internal_said]),
        ("a malformed told head is core's ending", vec![malformed, unkept], None, &error, vec![malformed, refused, internal_said]),
    ] {
        let report = Report {
            findings: findings.into_iter().map(str::to_owned).collect(), stop_line: stop_line.map(str::to_owned),
            stop_kind: [cjin_report::StopKind::Told].into(), total_unknown: true, ..Report::default()
        };
        match problem_report(report, error, false, true, 0, &|_| None, &|| None, &|_| None, &|_| {}) {
            Err(text) if text.lines().collect::<Vec<_>>() == expected => {}
            Err(text) => failures.push(format!("{row}: got {:?}, expected {expected:?}", text.lines().collect::<Vec<_>>())),
            Ok(_) => failures.push(format!("{row}: text gave a report")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn refusal_and_stop_reach_the_user_in_moment_order() {
    let mut failures = Vec::new();
    for (row, error, expected_exit, expected_lines) in [
        (
            "refusal before stop",
            failed(concat!(
                "4:finding: Jin was told to stop; it ended 0 runs and launched nothing more.\n",
                "a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "tool fault: internal; slower path: the tests run by their own tool, without Jin",
            )),
            4,
            vec![
                "finding: Jin was told to stop; it ended 0 runs and launched nothing more.",
                "a write reached a store Jin opened read-only and the store refused it (learn_program).",
                "cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin",
            ],
        ),
        (
            "refusal at stop",
            told(concat!(
                "finding: a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "finding: tool fault: internal; slower path: the tests run by their own tool, without Jin\n",
                "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.",
            )),
            5,
            vec![
                "finding: a write reached a store Jin opened read-only and the store refused it (learn_program).",
                "finding: tool fault: internal; slower path: the tests run by their own tool, without Jin",
                "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.",
            ],
        ),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let result = problem_report(Report::default(), &error, false, false, 0, &|_| None, &|| None, &|_| None, &|_| {});
            let (exit, text) = match result {
                Ok(report) => (report.exit, report.text()),
                Err(text) => (4, text),
            };
            assert_eq!(exit, expected_exit, "{row}: {text}");
            let lines: Vec<_> = text.lines().collect();
            let mut start = 0;
            for expected in &expected_lines {
                let offset = lines[start..].iter().position(|line| line == expected)
                    .unwrap_or_else(|| panic!("{row}: missing or out-of-order {expected:?} in {text:?}"));
                start += offset + 1;
            }
            assert_eq!(lines.last(), expected_lines.last(), "{row}: {text}");
        });
        if checked.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn the_ending_hook_sees_the_final_exit() {
    for (refusal, expected) in [(None, 5), (Some("tool fault: git; slower path: retry git"), 4)] {
        let report = Report { exit: 5, refusal: refusal.map(String::from), ..Report::default() };
        let seen = std::cell::Cell::new(None);
        let ending = |report: &mut Report| {
            seen.set(Some(report.exit));
            report.findings.push("ending ran".into());
        };
        let said = |ended| Some(cjin_report::told_stop_line(ended));
        let report = problem_report(report, &told(PYTEST_STOPPED), true, true, 1, &said, &|| None, &|_| None, &ending).unwrap();
        assert_eq!(report.exit, expected);
        assert_eq!(seen.get(), Some(expected));
        assert_eq!(report.findings.iter().filter(|line| *line == "ending ran").count(), 1);
        if expected == 5 {
            let line = report.stop_line.unwrap();
            assert!(line.ends_with("Repeat the same command."));
            assert_eq!(line.matches("Repeat the same command.").count(), 1);
        }
    }
}

#[test]
fn a_told_stop_lowered_to_exit_4_has_no_repeat_sentence() {
    let said = |ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
    let report = Report { refusal: Some("tool fault: git; slower path: retry git".into()), ..Report::default() };
    let report = problem_report(report, &told(PYTEST_STOPPED), true, false, 1, &said, &|| None, &|_| None, &|_| {}).unwrap();
    assert_eq!(report.exit, 4);
    let text = report.text();
    assert!(text.contains("Jin was told to stop;"), "{text}");
    assert!(!text.contains("Repeat the same command."), "{text}");
}

#[test]
fn json_store_open_notice_is_a_finding_before_the_fault() {
    for (error, notice) in [(
        "4:finding: receipt r: environment variable TOKEN was rewritten\nstore not ready, nothing run: the store is locked\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first",
        "receipt r: environment variable TOKEN was rewritten",
    )] {
        let report = problem_report(Report::default(), &failed(error), true, false, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap();
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["exit"], 4, "{json}");
        assert_eq!(json["fault"]["reason"], "store-not-ready", "{json}");
        assert_eq!(json["findings"].as_array().unwrap().iter().filter(|line| *line == notice).count(), 1, "{json}");
        let refusal = json["refusal"].as_str().unwrap();
        assert!(!refusal.contains(notice), "{json}");
        assert!(refusal.contains("the store is locked"), "{json}");
    }
}

#[test]
fn json_refusal_does_not_repeat_a_told_finding() {
    let told_line = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    let report = Report { findings: vec![told_line.to_owned()], ..Report::default() };
    let said = |ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
    let report = problem_report(report, &failed("4:refused"), true, true, 0, &said, &|| None, &|_| None, &|_| {}).unwrap();
    assert_eq!(report.exit, 4);
    assert_eq!(report.findings, [told_line]);
    assert!(!report.shown_refusal().unwrap().lines().any(|line| line.starts_with("Jin was told to stop; it ended")));
}

#[test]
fn text_exit_4_ends_on_the_first_fault_and_json_keeps_met_order() {
    let refusal = "cargo:crates/a: cargo test --list passed its deadline\ntool fault: listing-timeout; slower path: A longer `[limits] build`";
    let ting = "4:Ting not ready, nothing run: Ting's index is stale: 2 files\ntool fault: ting-not-ready; slower path: The same command once Ting is ready";
    for (row, error, json, expected) in [
        (
            "text non-Ting fault",
            "4:git rev-parse failed\ntool fault: git; slower path: The same command once git answers",
            false,
            [
                "git rev-parse failed",
                "tool fault: git; slower path: The same command once git answers",
                "cargo:crates/a: cargo test --list passed its deadline",
                "cjin: tool fault: listing-timeout; slower path: A longer `[limits] build`",
            ],
        ),
        (
            "json Ting stop",
            ting,
            true,
            [
                "cargo:crates/a: cargo test --list passed its deadline",
                "tool fault: listing-timeout; slower path: A longer `[limits] build`",
                "Ting not ready, nothing run: Ting's index is stale: 2 files",
                "tool fault: ting-not-ready; slower path: The same command once Ting is ready",
            ],
        ),
    ] {
        let report = Report { refusal: Some(refusal.to_owned()), ..Report::default() };
        let result = problem_report(report, &failed(error), json, true, 0, &|_| None, &|| None, &|_| None, &|_| {});
        if json {
            let report = result.unwrap_or_else(|message| panic!("{row}: expected report, got {message}"));
            assert_eq!(report.exit, 4, "{row}");
            assert_eq!(report.refusal.as_deref().unwrap_or("").lines().collect::<Vec<_>>(), expected, "{row}");
        } else {
            let message = match result {
                Err(message) => message,
                Ok(_) => panic!("{row}: expected text error, got report"),
            };
            assert_eq!(message.lines().collect::<Vec<_>>(), expected, "{row}");
        }
    }
}

#[test]
fn exit_4_text_orders_held_before_the_whole_ending() {
    let report = Report {
        findings: vec!["a finding".into()],
        refusal: Some("listing failed\ntool fault: listing-timeout; slower path: retry listing".into()),
        default_base: Some("default base line".into()),
        ..Report::default()
    };
    let text = problem_report(
        report,
        &failed("4:git rev-parse failed\ntool fault: git; slower path: retry git"),
        false,
        false,
        0,
        &|_| Some("stop line".into()),
        &|| Some("held line".into()),
        &|_| None,
        &|_| {},
    ).err().expect("text mode must return an error");
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines, [
        "finding: a finding",
        "held line",
        "git rev-parse failed",
        "tool fault: git; slower path: retry git",
        "stop line",
        "listing failed",
        "default base line",
        "cjin: tool fault: listing-timeout; slower path: retry listing",
    ]);
    assert!(lines[..lines.len() - 1].iter().all(|line| !line.starts_with("cjin: ")));
    assert!(lines.last().is_some_and(|line| line.starts_with("cjin: ")));
}

#[test]
fn exit_4_text_keeps_findings_before_the_call_ending() {
    let unsaved = format!("4:{PYTEST_STOPPED}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p");
    let fault = "4:git rev-parse failed\ntool fault: git; slower path: retry git";
    let earlier = "listing failed\ntool fault: listing-timeout; slower path: retry listing";
    let default_base = "4:git merge-base HEAD @{upstream}: HEAD's upstream is origin/main, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>.\ntool fault: git; slower path: the same command with --base <revision>";
    let findings = [
        "could not remove /tmp/h: Operation not permitted (os error 1)",
        "prune not done: store not ready",
    ];
    for (row, error, refusal, json, expected) in [
        (
            "earlier refusal", failed(fault), Some(earlier), false,
            vec![
                "finding: could not remove /tmp/h: Operation not permitted (os error 1)",
                "finding: prune not done: store not ready",
                "git rev-parse failed",
                "tool fault: git; slower path: retry git",
                "listing failed",
                "cjin: tool fault: listing-timeout; slower path: retry listing",
            ],
        ),
        (
            "unsaved stop", told(&unsaved), None, false,
            vec![
                "finding: could not remove /tmp/h: Operation not permitted (os error 1)",
                "finding: prune not done: store not ready",
                "pytest was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
                "store not ready, results not kept: r",
                "cjin: tool fault: store-not-ready; slower path: p",
            ],
        ),
        (
            "default base", failed(default_base), None, false,
            vec![
                "finding: could not remove /tmp/h: Operation not permitted (os error 1)",
                "finding: prune not done: store not ready",
                "git merge-base HEAD @{upstream}: HEAD's upstream is origin/main, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>.",
                "cjin: tool fault: git; slower path: the same command with --base <revision>",
            ],
        ),
        ("json findings", failed(fault), Some(earlier), true, vec![]),
    ] {
        let report = Report {
            findings: findings.iter().map(|finding| (*finding).to_owned()).collect(),
            refusal: refusal.map(str::to_owned),
            ..Report::default()
        };
        let result = problem_report(report, &error, json, false, 0, &|_| None, &|| None, &|_| None, &|_| {});
        if json {
            let report = result.unwrap_or_else(|message| panic!("{row}: expected report, got {message}"));
            assert_eq!(report.findings, findings, "{row}");
        } else {
            let text = result.err().unwrap_or_else(|| panic!("{row}: expected text error"));
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(lines, expected, "{row}");
            assert!(lines.last().is_some_and(|line| line.starts_with("cjin: tool fault:")), "{row}");
        }
    }
}

#[test]
fn exit_one_with_a_told_stop_ends_on_the_stop_without_a_repeat_suffix() {
    for (row, run_failed, error, ended, expected, stop_line) in [
        ("build stop", false, failed("1:cargo build failed: crates/a"), 0, &["Jin was told to stop; it ended 0 runs and launched nothing more."][..], Some("cargo build failed: crates/a")),
        ("failed run", true, told(PYTEST_STOPPED), 1, &["Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.", PYTEST_STOPPED][..], None),
    ] {
        let mut report = Report::default();
        if run_failed {
            report.stop_kept = Some(true);
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), reason: None, why_error: String::new(), seconds: Some(0.0), result_id: "result".into(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            });
        }
        let said = |ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
        let report = problem_report(report, &error, true, true, ended, &said, &|| None, &|_| None, &|_| {}).unwrap();
        assert_eq!(report.exit, 1, "{row}");
        assert_eq!(report.shown_findings().collect::<Vec<_>>(), expected, "{row}");
        if let Some(line) = stop_line {
            assert_eq!(report.stop_line.as_deref(), Some(line), "{row}");
        }
    }
}

#[test]
fn a_told_line_made_after_the_ending_says_whether_what_finished_is_kept() {
    let unsaved = told(&format!("4:{PYTEST_STOPPED}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p"));
    let missing = "tool fault: test-file-missing; slower path: The same command: the next listing drops a deleted file; if it repeats, report it";
    let missing_said = format!("cjin: {missing}");
    let missing_said = missing_said.as_str();
    let internal = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (row, error, ended, stop_kept, expected) in [
        ("ended 1, mark without finished work", told(PYTEST_STOPPED), 1, Some(true), vec![
            "Jin was told to stop; it ended 1 run and launched nothing more.", PYTEST_STOPPED, missing_said,
        ]),
        ("ended 1, no mark or finished work", told(PYTEST_STOPPED), 1, None, vec![
            "Jin was told to stop; it ended 1 run and launched nothing more.", PYTEST_STOPPED, missing_said,
        ]),
        ("ended 1, save failed before work finished", unsaved.clone(), 1, None, vec![
            "Jin was told to stop; it ended 1 run and launched nothing more.",
            PYTEST_STOPPED, "store not ready, results not kept: r", "cjin: tool fault: store-not-ready; slower path: p",
        ]),
        ("ended 1, unkept mark without finished work", told(PYTEST_STOPPED), 1, Some(false), vec![
            "Jin was told to stop; it ended 1 run and launched nothing more.", PYTEST_STOPPED, missing_said,
        ]),
        ("ended 0, no clause", failed("4:x"), 0, None, vec![
            "Jin was told to stop; it ended 0 runs and launched nothing more.", "x", internal, missing_said,
        ]),
    ] {
        let faults = if error == unsaved { vec![] } else { vec![cjin_cases::ToolFault::test_file_missing()] };
        let report = Report { faults, stop_kept, ..Report::default() };
        let said = |ended| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended);
        let Err(text) = problem_report(report, &error, false, true, ended, &said, &|| None, &|_| None, &|_| {}) else { panic!("{row}: text gave a report") };
        assert_eq!(text.lines().collect::<Vec<_>>(), expected, "{row}");
    }
}

#[test]
fn receipt_state_without_a_run_controls_the_stop_clause_on_error() {
    let saved = "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved.";
    let lost = "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept.";
    let bare = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    let unkept = "store not ready, results not kept: r";
    for (receipt_written, error, expected, message) in [
        (Some(true), failed("4:git failed\ntool fault: git; slower path: retry"), saved, "git failed"),
        (Some(false), failed("4:store not ready, results not kept: r\ntool fault: store-not-ready; slower path: retry"), lost, unkept),
        (Some(false), told(PYTEST_STOPPED), lost, PYTEST_STOPPED),
        (Some(true), failed("4:store not ready, results not kept: r"), saved, unkept),
        (None, failed("4:store not ready, results not kept: r"), bare, unkept),
    ] {
        let report = problem_report(
            Report { receipt_written, ..Report::default() }, &error, true, false, 0,
            &|ended| Some(cjin_report::told_stop_line(ended)), &|| None, &|_| None, &|_| {},
        ).unwrap();
        assert_eq!(report.exit, 4, "{receipt_written:?} {error:?}");
        assert_eq!(report.shown_refusal().unwrap().lines().next(), Some(expected), "{receipt_written:?} {error:?}");
        assert_eq!(report.refusal_endings, [(None, expected.to_owned())], "{receipt_written:?} {error:?}");
        let held = report.refusal.as_deref().unwrap();
        assert_eq!(held.lines().next(), Some(message), "{receipt_written:?} {error:?}");
        assert!(!held.contains("Jin was told to stop; it ended"), "{receipt_written:?} {error:?}: {held}");
    }
}

#[test]
fn only_a_told_stop_makes_an_entry_and_the_earlier_body_stays_as_it_was() {
    let earlier = "git rev-parse failed\ntool fault: git; slower path: g";
    let message = "listing passed its deadline\ntool fault: listing-timeout; slower path: l";
    let saved = "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved.";
    for stopped in [true, false] {
        let report = Report { refusal: Some(earlier.to_owned()), receipt_written: Some(true), ..Report::default() };
        let report = problem_report(
            report, &failed(&format!("4:{message}")), true, false, 0,
            &|ended| stopped.then(|| cjin_report::told_stop_line(ended)), &|| None, &|_| None, &|_| {},
        ).unwrap();
        assert_eq!(report.exit, 4, "stopped={stopped}");
        if stopped {
            assert_eq!(report.refusal_endings, [(Some(earlier.to_owned()), saved.to_owned())]);
            assert_eq!(report.refusal.as_deref(), Some(message));
            assert_eq!(report.shown_refusal(), Some(format!("{earlier}\n{saved}\n{message}")));
        } else {
            assert!(report.refusal_endings.is_empty());
            assert_eq!(report.refusal, Some(format!("{earlier}\n{message}")));
        }
    }
}

#[test]
fn an_entry_already_held_is_shown_once() {
    for json in [true, false] {
        let report = Report {
            refusal_endings: vec![(Some("first body".into()), "first ending".into())],
            refusal: Some("second body".into()),
            ..Report::default()
        };
        let result = problem_report(
            report, &failed("4:third\ntool fault: git; slower path: g"), json, false, 0,
            &|_| None, &|| None, &|_| None, &|_| {},
        );
        let text = match result {
            Ok(report) => {
                assert!(json, "text mode must return an error");
                assert_eq!(report.refusal_endings, [(Some("first body".to_owned()), "first ending".to_owned())]);
                report.shown_refusal().unwrap()
            }
            Err(text) => {
                assert!(!json, "json mode must return the report: {text}");
                text
            }
        };
        for part in ["first body", "first ending", "second body", "third"] {
            assert_eq!(text.matches(part).count(), 1, "json={json}, {part}: {text}");
        }
    }
}

#[test]
fn a_told_stop_outranked_only_by_a_fault_met_before_the_signal() {
    let stopped = told(PYTEST_STOPPED);
    let fault_line = "tool fault: git; slower path: g";
    for (row, late, remaining, expected_exit) in [
        ("told stop with a fault met after the signal", true, 1, 5),
        ("told stop with a fault met after the signal, nothing left", true, 0, 5),
        ("told stop with a fault met before the signal", false, 1, 4),
    ] {
        for json in [false, true] {
            let mut report = Report { remaining, ..Report::default() };
            if late {
                report.add_late_fault(LateFault { fault: ToolFault::new("git", "g"), met: Instant::now() });
            } else {
                report.add_fault(ToolFault::new("git", "g"));
            }
            match problem_report(report, &stopped, json, false, 0, &|_| None, &|| None, &|_| None, &|_| {}) {
                Ok(report) => {
                    assert_eq!(report.exit, expected_exit, "{row}, json={json}");
                    if expected_exit == 5 && json {
                        assert!(report.findings.iter().any(|line| line == fault_line), "{row}: {:?}", report.findings);
                    }
                    if expected_exit == 5 && !json {
                        let text = report.text();
                        let lines: Vec<&str> = text.lines().collect();
                        assert!(lines[..lines.len() - 1].iter().any(|line| line.ends_with(fault_line)), "{row}: {text}");
                        assert!(!lines[lines.len() - 1].contains("tool fault:"), "{row}: {text}");
                    }
                }
                Err(text) => {
                    assert_eq!(expected_exit, 4, "{row}, json={json}: {text}");
                    assert!(!json, "{row}: json gave text {text}");
                    assert_eq!(text.lines().last(), Some("cjin: tool fault: git; slower path: g"), "{row}");
                }
            }
        }
    }
}

#[test]
fn a_json_stop_names_a_late_fault_before_the_stop() {
    let mut report = Report::default();
    report.add_late_fault(LateFault { fault: ToolFault::new("git", "g"), met: Instant::now() });
    let report = problem_report(report, &failed("1:finding"), true, true, 0, &|_| None, &|| None, &|_| None, &|_| {}).unwrap();
    assert_eq!(report.exit, 1);
    assert_eq!(report.findings, ["tool fault: git; slower path: g"]);
    assert_eq!(report.stop_line.as_deref(), Some("finding"));
}
