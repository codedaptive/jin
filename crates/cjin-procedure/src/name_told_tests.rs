// codechi:test zut
use crate::name_told::name_told;
use cjin_cases::ToolFault;
use cjin_report::{Report, StopKind};

const TOLD: &str = "ting:ccting reach was ended because Jin was told to stop.";
const RAW: &str = "ccting reach was ended because Jin was told to stop.";
const TOLD_LINE: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work. ccting reach was ended because Jin was told to stop.";
const GIT_TOLD: &str = "git cat-file --batch was stopped because Jin was told to stop.";
const BOUND_LINE: &str = "the bound passed; roots not listed: py:b. cut";

#[test]
fn a_told_stop_another_error_outlived_is_named_once_in_the_findings() {
    let git = ToolFault::new("git", "retry");
    for (label, told, stop_line, stop_kind, before, after) in [
        ("not told", None, None, None, vec!["earlier"], vec!["earlier"]),
        ("another error ends the call", Some(TOLD), None, None, vec!["earlier"], vec!["earlier", RAW, TOLD_LINE]),
        ("a failed test ends the call", Some(TOLD), Some("ran fail t"), Some(StopKind::Failed), vec![], vec![RAW, TOLD_LINE]),
        ("the raw line is already a finding", Some(TOLD), None, None, vec![RAW, "earlier"], vec![RAW, "earlier", TOLD_LINE]),
        ("the call already ends as told", Some(TOLD), Some(TOLD_LINE), Some(StopKind::Told), vec![], vec![]),
        ("a finding already says it", Some(TOLD), None, None, vec![TOLD_LINE], vec![TOLD_LINE]),
        ("a runner's told line is not the call's", Some(TOLD), None, None, vec![GIT_TOLD], vec![GIT_TOLD, RAW, TOLD_LINE]),
        ("a bound line is not the told line", Some(TOLD), None, None, vec![BOUND_LINE], vec![BOUND_LINE, RAW, TOLD_LINE]),
    ] {
        let mut report = Report {
            faults: vec![git.clone()], findings: before.into_iter().map(String::from).collect(),
            stop_line: stop_line.map(String::from), stop_kind, exit: 4, ..Report::default()
        };
        name_told(told.map(String::from), 1, true, &mut report);
        assert_eq!(report.findings, after, "{label}");
        assert_eq!(report.faults, [git.clone()], "{label}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{label}");
        assert_eq!(report.stop_kind, stop_kind, "{label}");
        assert_eq!(report.exit, 4, "{label}");
    }
}

#[test]
fn a_told_stop_with_no_other_ending_ends_the_call_with_exit_5() {
    for (label, told, no_error, exit, work_stopped, last, stop_kind, findings, unknown) in [
        ("told is the only ending", Some(TOLD), true, 5, format!("\"work_stopped\":\"{TOLD_LINE}\""), Some(TOLD_LINE), Some(StopKind::Told), vec![GIT_TOLD, RAW], true),
        ("an error ends the call", Some(TOLD), false, 0, "\"work_stopped\":null".into(), None, None, vec![GIT_TOLD, RAW, TOLD_LINE], true),
        ("not told", None, true, 0, "\"work_stopped\":null".into(), None, None, vec![GIT_TOLD], false),
    ] {
        let mut report = Report { findings: vec![GIT_TOLD.into()], ..Report::default() };
        name_told(told.map(String::from), 1, no_error, &mut report);
        assert_eq!(report.exit, exit, "{label}");
        let json = report.json();
        assert!(json.contains(&work_stopped), "{label}: {json}");
        assert!(json.contains("\"stop_line\":null"), "{label}: {json}");
        if let Some(last) = last {
            assert_eq!(report.text().lines().last(), Some(last), "{label}");
        }
        assert_eq!(report.stop_kind, stop_kind, "{label}");
        assert_eq!(report.findings, findings, "{label}");
        assert_eq!(report.total_unknown, unknown, "{label}");
    }
}

#[test]
fn the_told_line_comes_before_the_fault_line() {
    let mut report = Report { faults: vec![ToolFault::new("git", "retry")], exit: 4, ..Report::default() };
    name_told(Some(TOLD.into()), 1, true, &mut report);
    let text = report.text();
    let told = text.find(TOLD_LINE).unwrap();
    let fault = text.find("tool fault: git; slower path: retry").unwrap();
    assert!(told < fault, "{text}");
}
