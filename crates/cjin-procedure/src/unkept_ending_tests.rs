// codechi:test zut
use crate::unkept_ending::unkept_ending;
use cjin_report::{Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};
use std::collections::BTreeSet;

const SAVE: &str = "store not ready, results not kept: database unavailable";
const STORE_FAULT: &str = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";

fn shown(report: &Report) -> Vec<&str> {
    report.shown_findings().map(String::as_str).collect()
}

#[test]
fn a_failed_save_at_exit_4_names_the_stop_once() {
    let ting = "4:Ting not ready: gone\ntool fault: ting-not-ready; slower path: wait for Ting";
    let ting_told = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
    for (label, stop_line, kind, findings, result, error, held, expected_findings) in [
        ("a told stop line moves into findings with its clause", Some(TOLD), Some(StopKind::Told), vec![], Ok(()),
            format!("4:{SAVE}\n{STORE_FAULT}"), None, vec![format!("{TOLD} What finished is not kept.")]),
        ("a bound stop line moves into findings with its clause", Some("the bound passed. cut"), Some(StopKind::Bound), vec![], Ok(()),
            format!("4:{SAVE}\n{STORE_FAULT}"), None, vec!["the bound passed. cut. What finished is not kept.".to_string()]),
        ("a stop line already held is not named twice", Some(TOLD), Some(StopKind::Told), vec![], Ok(()),
            format!("4:{SAVE}\n{STORE_FAULT}"), Some(format!("{TOLD} What finished is saved.")), vec![format!("{TOLD} What finished is not kept.")]),
        ("a finding quoting the same saved ending stays verbatim", Some(TOLD), Some(StopKind::Told),
            vec![format!("{TOLD} What finished is saved.")], Ok(()), format!("4:{SAVE}\n{STORE_FAULT}"), None,
            vec![format!("{TOLD} What finished is saved."), format!("{TOLD} What finished is not kept.")]),
        ("a runner stop stays in findings as written", None, Some(StopKind::Told), vec![cjin_runner::told_to_stop("test_three")], Ok(()),
            format!("4:{SAVE}\n{STORE_FAULT}"), None, vec![cjin_runner::told_to_stop("test_three")]),
        ("a fault in the result ends the cause", None, None, vec![], Err(RunFault::Failed(ting.to_string())),
            format!("4:{SAVE}\ntool fault: ting-not-ready; slower path: wait for Ting"), None, vec!["Ting not ready: gone".to_string()]),
        ("a stop in the result stays in findings as written", None, None, vec![], Err(RunFault::Stopped(RunStop::Ended, ting_told.to_string())),
            format!("4:{SAVE}\n{STORE_FAULT}"), None, vec![ting_told.to_string()]),
        ("an error that is no fault stays in findings as written", None, None, vec![], Err(RunFault::Failed("4:boom".to_string())),
            format!("4:{SAVE}\n{STORE_FAULT}"), None, vec!["4:boom".to_string()]),
        ("a store-not-ready error is named once, by the save line", None, None, vec![], Err(RunFault::Failed(format!("4:{SAVE}\n{STORE_FAULT}"))),
            format!("4:{SAVE}\n{STORE_FAULT}"), None, vec![]),
        ("a held bound line says it is not kept", Some(TOLD), Some(StopKind::Told), vec![],
            Ok(()), format!("4:{SAVE}\n{STORE_FAULT}"), Some("the bound passed. cut".to_string()),
            vec!["the bound passed. cut. What finished is not kept.".to_string(), format!("{TOLD} What finished is not kept.")]),
    ] {
        let mut report = Report {
            exit: 5, stop_line: stop_line.map(String::from), stop_kind: kind.into_iter().collect(), findings, ..Report::default()
        };
        if let Some(line) = held {
            report.hold_ending(line);
        }
        assert_eq!(unkept_ending(&mut report, result, "database unavailable"), Err(RunFault::Failed(error)), "{label}");
        assert_eq!(report.exit, 4, "{label}");
        assert_eq!(report.receipt_written, Some(false), "{label}");
        assert_eq!(report.stop_line, None, "{label}");
        assert_eq!(shown(&report), expected_findings, "{label}");
    }
}

#[test]
fn an_unkept_ending_survives_a_later_saved_ending() {
    let mut run = failing_run();
    run.outcome = "pass".into();
    run.reads = vec![cjin_rows::Row::isolation("t", &BTreeSet::new(), false)];
    let mut report = Report {
        exit: 1, stop_line: Some(TOLD.into()), stop_kind: BTreeSet::from([StopKind::Told]),
        stop_kept: Some(true), ran: vec![run], ..Report::default()
    };
    report.hold_ending("the bound passed. cut".into());
    assert_eq!(unkept_ending(&mut report, Ok(()), "database unavailable"), Ok(()));
    assert_eq!(report.receipt_written, Some(false));
    assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."));
    assert_eq!(report.stop_kept, Some(false));
    assert_eq!(shown(&report),["the bound passed. cut. What finished is not kept.", SAVE]);
    report.complete_ending(Some(true));
    assert_eq!(report.receipt_written, Some(false));
    assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."));
    assert_eq!(report.stop_kept, Some(false));
    assert_eq!(shown(&report),["the bound passed. cut. What finished is not kept.", SAVE]);
}

#[test]
fn a_failed_save_never_ends_on_a_late_fault() {
    let git = "tool fault: git; slower path: retry";
    for (label, early, last) in [
        ("only a late fault", None, STORE_FAULT),
        ("an early fault behind a late one", Some(cjin_cases::ToolFault::new("git", "retry")), git),
    ] {
        let mut report = Report { exit: 5, ..Report::default() };
        report.add_late_fault(cjin_report::LateFault {
            fault: cjin_cases::ToolFault::new("tool-failed", "retry placement"), met: std::time::Instant::now(),
        });
        if let Some(fault) = early {
            report.add_fault(fault);
        }
        assert_eq!(unkept_ending(&mut report, Ok(()), "database unavailable"), Err(RunFault::Failed(format!("4:{SAVE}\n{last}"))), "{label}");
        assert_eq!(report.exit, 4, "{label}");
        assert!(report.faults.iter().any(|fault| fault.reason == "tool-failed"), "{label}");
    }
}

#[test]
fn a_found_failure_in_the_result_exits_1_and_names_it_without_its_tag() {
    let told_unkept = format!("{TOLD} What finished is not kept.");
    for (label, exit, stop_line, kind, result, reason, expected_stop, expected_kinds, expected_findings) in [
        ("a found failure is the stop line", 0, None, None, Err(RunFault::Failed("1:a does not compile".into())),
            "database unavailable", "a does not compile", vec![StopKind::Listing], vec![SAVE]),
        ("a found failure after a told stop takes the stop line", 5, Some(TOLD), Some(StopKind::Told),
            Err(RunFault::Failed("1:a does not compile".into())), "database unavailable", "a does not compile",
            vec![StopKind::Told, StopKind::Listing], vec![told_unkept.as_str(), SAVE]),
        ("a listing stop outranks a store that became unusable after launch", 5, Some("a build failed"), Some(StopKind::Listing),
            Ok(()), "disk I/O error", "a build failed", vec![StopKind::Listing], vec!["store not ready, results not kept: disk I/O error"]),
    ] {
        let mut report = Report { exit, stop_line: stop_line.map(String::from), stop_kind: kind.into_iter().collect(), ..Report::default() };
        assert_eq!(unkept_ending(&mut report, result, reason), Ok(()), "{label}");
        assert_eq!(report.exit, 1, "{label}");
        assert_eq!(report.receipt_written, Some(false), "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(expected_stop), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(shown(&report),expected_findings, "{label}");
        let text = report.text();
        let finding_at = text.find(expected_findings.last().unwrap()).unwrap_or_else(|| panic!("{label}: {text}"));
        let stop_at = text.rfind(expected_stop).unwrap_or_else(|| panic!("{label}: {text}"));
        assert!(finding_at < stop_at, "{label}: {text}");
    }
}

#[test]
fn a_failed_save_after_no_progress_says_in_findings_that_what_finished_is_not_kept() {
    let no_progress = "2 test runs started, and neither a finished test nor the whole listing of a root was saved.";
    let mut report = Report {
        exit: 4, faults: vec![cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")], ..Report::default()
    };
    report.hold_ending("the bound passed; tests left: py:a/test_x.py::t1 (1). cut".into());
    report.findings.push(no_progress.into());
    assert_eq!(unkept_ending(&mut report, Ok(()), "database unavailable"),
        Err(RunFault::Failed(format!("4:{SAVE}\ntool fault: no-progress; slower path: a longer --within, or none"))));
    assert_eq!(report.exit, 4);
    assert_eq!(report.refusal, None);
    assert_eq!(shown(&report),["the bound passed; tests left: py:a/test_x.py::t1 (1). cut. What finished is not kept.", no_progress]);
}

#[test]
fn a_disputed_receipt_after_a_told_or_bound_ending_is_the_stop_at_exit_1() {
    let ting = "4:Ting not ready: gone\ntool fault: ting-not-ready; slower path: wait for Ting";
    let dispute = "zone:a zut: the store refused its receipt: py:t is disputed: a run of the same code did not pass.";
    let told_unkept = format!("{TOLD} What finished is not kept.");
    for (label, ending, kind, unkept) in [
        ("told, then a dispute", TOLD, StopKind::Told, told_unkept.as_str()),
        ("bound, then a dispute", "the bound passed. cut", StopKind::Bound, "the bound passed. cut. What finished is not kept."),
    ] {
        let mut report = Report { exit: 5, stop_line: Some(ending.into()), stop_kind: BTreeSet::from([kind]), ..Report::default() };
        crate::refused_receipt::refused_receipt(&mut report, "zone:a", "zut", "py:t is disputed: a run of the same code did not pass.");
        assert_eq!(unkept_ending(&mut report, Err(RunFault::Failed(ting.to_string())), "database unavailable"), Ok(()), "{label}");
        assert_eq!(report.exit, 1, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([kind, StopKind::Disputed]), "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(dispute), "{label}");
        let faults: Vec<String> = report.faults.iter().map(cjin_cases::ToolFault::line).collect();
        assert_eq!(faults, ["tool fault: ting-not-ready; slower path: wait for Ting", STORE_FAULT], "{label}");
        assert_eq!(shown(&report),[unkept, "Ting not ready: gone", SAVE], "{label}");
        let text = report.text();
        assert_eq!(text.lines().last(), Some(dispute), "{label}: {text}");
        let ending_at = text.find(&format!("finding: {unkept}")).unwrap_or_else(|| panic!("{label}: {text}"));
        assert!(ending_at < text.rfind(dispute).unwrap_or(0), "{label}: {text}");
        let json = report.json();
        assert!(json.contains(&format!("\"stop_line\":\"{dispute}\"")), "{label}: {json}");
        let named = [unkept, "Ting not ready: gone", SAVE, "tool fault: ting-not-ready; slower path: wait for Ting", STORE_FAULT];
        assert!(json.contains(&format!("\"findings\":[\"{}\"]", named.join("\",\""))), "{label}: {json}");
    }
}

fn failing_run() -> cjin_report::Ran {
    cjin_report::Ran {
        case: cjin_cases::TestCase { id: "py:t".into(), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: "t".into() } },
        outcome: "fail".into(), seconds: Some(0.5), why_error: String::new(), reason: None, result_id: String::new(), output: String::new(),
        rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(500), file_duration_ms: None,
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH + std::time::Duration::from_millis(500),
        ended_monotonic: std::time::Instant::now() + std::time::Duration::from_millis(500),
        evidence: Default::default(), tests_left: vec![], staged_run: None,
    }
}

#[test]
fn a_failure_after_a_told_or_bound_ending_is_the_stop_at_exit_1() {
    let ting = "4:Ting not ready: gone\ntool fault: ting-not-ready; slower path: wait for Ting";
    let failure = "ran fail  0.50s py:t";
    let told_unkept = format!("{TOLD} What finished is not kept.");
    for (label, ending, kind, unkept) in [
        ("told, then a failure", TOLD, StopKind::Told, told_unkept.as_str()),
        ("bound, then a failure", "the bound passed. cut", StopKind::Bound, "the bound passed. cut. What finished is not kept."),
    ] {
        let mut report = Report {
            exit: 5, stop_line: Some(ending.into()), stop_kind: BTreeSet::from([kind]), stop_kept: Some(true), ran: vec![failing_run()],
            ..Report::default()
        };
        report.first_stop(0, 0);
        assert_eq!(unkept_ending(&mut report, Err(RunFault::Failed(ting.to_string())), "database unavailable"), Ok(()), "{label}");
        assert_eq!(report.exit, 1, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([kind, StopKind::Failed]), "{label}");
        assert_eq!(report.stop_kept, None, "{label}");
        let faults: Vec<String> = report.faults.iter().map(cjin_cases::ToolFault::line).collect();
        assert_eq!(faults, ["tool fault: ting-not-ready; slower path: wait for Ting", STORE_FAULT], "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(failure), "{label}");
        assert_eq!(shown(&report),[unkept, "Ting not ready: gone", SAVE], "{label}");
        let text = report.text();
        assert_eq!(text.lines().last(), Some(failure), "{label}: {text}");
        let ending_at = text.find(&format!("finding: {unkept}")).unwrap_or_else(|| panic!("{label}: {text}"));
        assert!(ending_at < text.rfind(failure).unwrap_or(0), "{label}: {text}");
        let json = report.json();
        assert!(json.contains(&format!("\"stop_line\":\"{failure}\"")), "{label}: {json}");
        let named = [unkept, "Ting not ready: gone", SAVE, "tool fault: ting-not-ready; slower path: wait for Ting", STORE_FAULT];
        assert!(json.contains(&format!("\"findings\":[\"{}\"]", named.join("\",\""))), "{label}: {json}");
        assert!(json.contains("\"work_stopped\":null"), "{label}: {json}");
    }
}
