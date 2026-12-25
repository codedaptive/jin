// codechi:test zut
use super::problem_report::problem_report;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn errors_respect_findings_stops_and_failed_runs() {
    let stopped = cjin_runner::told_to_stop("pytest");
    let unsaved = format!("4:{stopped}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p");
    for (error, allow, failed, earlier, expected, token) in [
        ("fault", true, false, None, Err(()), "fault"),
        ("1:finding", true, false, None, Ok(1), "finding"),
        ("1:finding", false, false, None, Err(()), "finding"),
        ("3:x", true, false, None, Err(()), "x"),
        (stopped.as_str(), false, false, None, Ok(5), stopped.as_str()),
        (stopped.as_str(), false, false, Some("refused"), Err(()), "refused"),
        (unsaved.as_str(), false, false, None, Err(()), "cjin: tool fault: store-not-ready; slower path: p"),
        ("4:fault", true, true, None, Ok(1), "fault"),
    ] {
        let mut report = Report { refusal: earlier.map(str::to_owned), ..Report::default() };
        if failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        let row = format!("{error} allow={allow} failed={failed} earlier={earlier:?}");
        let result = problem_report(report, error, false, allow, &|_, _| None, &|| None);
        assert_eq!(result.as_ref().map(|r| r.exit).map_err(|_| ()), expected, "{row}");
        match result {
            Err(message) => {
                assert!(message.lines().any(|line| line == token), "{row}");
                let ending = if error == unsaved {
                    "cjin: tool fault: store-not-ready; slower path: p"
                } else {
                    "cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin"
                };
                assert_eq!(message.lines().last(), Some(ending), "{row}");
            }
            Ok(report) if failed => assert_eq!(
                report.refusal.as_deref().and_then(|s| s.lines().next()), Some(token), "{row}"
            ),
            Ok(report) => assert_eq!(report.findings.first().map(String::as_str), Some(token), "{row}"),
        }
    }
}

#[test]
fn a_save_that_failed_after_launch_ends_on_store_not_ready() {
    let store = "store not ready, results not kept: the store is locked";
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let stopped = cjin_runner::told_to_stop("the save");
    for (error, stop_line) in [
        (format!("4:{store}\n{fault}"), "cjin was told to stop: it ended 0 runs and launched nothing more; what finished is not kept."),
        (format!("4:{store}\n{stopped}\n{fault}"), "cjin was told to stop: it ended 1 run and launched nothing more; what finished is not kept."),
    ] {
        for json in [false, true] {
            let row = format!("{error} json={json}");
            let stop = |ended, kept| crate::stop_line::stop_line(&std::sync::atomic::AtomicBool::new(false), ended, kept);
            let text = if json {
                let report = problem_report(Report::default(), &error, true, false, &stop, &|| None).unwrap();
                assert_eq!(report.exit, 4, "{row}");
                let value: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
                assert_eq!(value["exit"], 4, "{row}");
                assert_eq!(value["fault"], serde_json::json!({
                    "reason": "store-not-ready",
                    "slower_path": "The same command once the store is ready; if it stays slow, cjin prune first"
                }), "{row}");
                report.text()
            } else {
                problem_report(Report::default(), &error, false, false, &stop, &|| None).err().expect("text mode must return an error")
            };
            if json {
                assert_eq!(text.lines().last(), Some("tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{row}\n{text}");
                assert!(text.lines().any(|line| line == format!("refused: {stop_line}")), "{row}\n{text}");
                let unstopped = problem_report(Report::default(), &error, true, false, &|_, _| None, &|| None).unwrap().text();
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
            format!("4:git rev-parse HEAD: failed\n{fault}"),
            vec!["git rev-parse HEAD: failed", "no upstream: taken against the fork point from develop (f0rk01); give --base <rev> to take another", "cjin: tool fault: git; slower path: the same command once git answers"],
        ),
        ("fault alone", format!("4:{fault}"), vec!["no upstream: taken against the fork point from develop (f0rk01); give --base <rev> to take another", "cjin: tool fault: git; slower path: the same command once git answers"]),
    ] {
        let report = Report { default_base: Some(fork.into()), ..Report::default() };
        let Err(text) = problem_report(report, &error, false, true, &|_, _| None, &|| None) else { panic!("{name}: text gave a report") };
        assert_eq!(text.lines().collect::<Vec<_>>(), want, "{name}");
        let report = Report { default_base: Some(fork.into()), ..Report::default() };
        let json: serde_json::Value = serde_json::from_str(&problem_report(report, &error, true, true, &|_, _| None, &|| None).unwrap().json()).unwrap();
        assert_eq!(json["default_base"], fork, "{name}");
    }
}

#[test]
fn a_read_only_refusal_from_core_exits_4_internal() {
    let refusal = cjin_store::ReadOnlyRefusal::new("save_inventory").to_string();
    for error in [refusal.clone(), format!("4:{refusal}")] {
        let Err(text) = problem_report(Report::default(), &error, false, true, &|_, _| None, &|| None) else { panic!("{error}: text gave a report") };
        assert_eq!(text.lines().last(), Some("cjin: tool fault: internal; slower path: the tests run by their own tool, without Jin"), "{error}");
        assert_eq!(text.lines().next(), Some("store opened read-only, write refused: save_inventory"), "{error}");
        let report = problem_report(Report::default(), &error, true, true, &|_, _| None, &|| None).unwrap();
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["exit"], 4, "{error}");
        assert_eq!(json["fault"]["reason"], "internal", "{error}");
    }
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
        let result = problem_report(report, error, json, true, &|_, _| None, &|| None);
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
        "4:git rev-parse failed\ntool fault: git; slower path: retry git",
        false,
        false,
        &|_, _| Some("stop line".into()),
        &|| Some("held line".into()),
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
    let stopped = cjin_runner::told_to_stop("pytest");
    let unsaved = format!("4:{stopped}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p");
    let fault = "4:git rev-parse failed\ntool fault: git; slower path: retry git";
    let earlier = "listing failed\ntool fault: listing-timeout; slower path: retry listing";
    let default_base = "4:git merge-base HEAD @{upstream}: HEAD's upstream is origin/main, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>.\ntool fault: git; slower path: the same command with --base <revision>";
    let findings = [
        "could not remove /tmp/h: Operation not permitted (os error 1)",
        "prune not done: store not ready",
    ];
    for (row, error, refusal, json, expected) in [
        (
            "earlier refusal", fault, Some(earlier), false,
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
            "unsaved stop", unsaved.as_str(), None, false,
            vec![
                "finding: could not remove /tmp/h: Operation not permitted (os error 1)",
                "finding: prune not done: store not ready",
                "pytest was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
                "store not ready, results not kept: r",
                "cjin: tool fault: store-not-ready; slower path: p",
            ],
        ),
        (
            "default base", default_base, None, false,
            vec![
                "finding: could not remove /tmp/h: Operation not permitted (os error 1)",
                "finding: prune not done: store not ready",
                "git merge-base HEAD @{upstream}: HEAD's upstream is origin/main, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>.",
                "cjin: tool fault: git; slower path: the same command with --base <revision>",
            ],
        ),
        ("json findings", fault, Some(earlier), true, vec![]),
    ] {
        let report = Report {
            findings: findings.iter().map(|finding| (*finding).to_owned()).collect(),
            refusal: refusal.map(str::to_owned),
            ..Report::default()
        };
        let result = problem_report(report, error, json, false, &|_, _| None, &|| None);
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
