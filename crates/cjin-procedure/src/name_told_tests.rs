// codechi:test zut
use crate::name_told::name_told;
use cjin_cases::ToolFault;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

const TOLD: &str = "ting:ccting reach was ended because Jin was told to stop.";
const RAW: &str = "ccting reach was ended because Jin was told to stop.";
const TOLD_LINE: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const REFUSED_LINE: &str = "Jin was told to stop; it ended 2 runs and launched nothing more.";
const GIT_TOLD: &str = "git cat-file --batch was stopped because Jin was told to stop.";
const BOUND_LINE: &str = "the bound passed; roots not listed: py:b. cut";

#[test]
fn a_told_stop_another_error_outlived_is_named_once_in_the_findings() {
    let git = ToolFault::new("git", "retry");
    for (label, told, ended, stop_line, kinds, before, expected_kinds, after) in [
        ("not told", None, 0, None, vec![], vec!["earlier"], vec![], vec!["earlier"]),
        ("another error ends the call", Some(TOLD), 1, None, vec![], vec!["earlier"], vec![StopKind::Told], vec!["earlier", RAW, TOLD_LINE]),
        ("a stop that refused the call adds no run", Some(TOLD), 2, None, vec![], vec!["earlier"], vec![StopKind::Told],
            vec!["earlier", RAW, REFUSED_LINE]),
        ("a failed test ends the call", Some(TOLD), 1, Some("ran fail t"), vec![StopKind::Failed], vec![],
            vec![StopKind::Failed, StopKind::Told], vec![RAW, TOLD_LINE]),
        ("the raw line is already a finding", Some(TOLD), 1, None, vec![], vec![RAW, "earlier"], vec![StopKind::Told], vec![RAW, "earlier", TOLD_LINE]),
        ("the call already ends as told", Some(TOLD), 1, Some(TOLD_LINE), vec![StopKind::Told], vec![], vec![StopKind::Told], vec![]),
        ("a finding already says it", Some(TOLD), 1, None, vec![StopKind::Told], vec![TOLD_LINE], vec![StopKind::Told], vec![TOLD_LINE]),
        ("a runner's told line is not the call's", Some(TOLD), 1, None, vec![], vec![GIT_TOLD], vec![StopKind::Told], vec![GIT_TOLD, RAW, TOLD_LINE]),
        ("a bound line is not the told line", Some(TOLD), 1, None, vec![StopKind::Bound], vec![BOUND_LINE],
            vec![StopKind::Bound, StopKind::Told], vec![BOUND_LINE, RAW, TOLD_LINE]),
    ] {
        let mut report = Report {
            faults: vec![git.clone()], stop_line: stop_line.map(String::from), stop_kind: kinds.into_iter().collect(),
            exit: 4, ..Report::default()
        };
        for line in before {
            match line {
                TOLD_LINE | BOUND_LINE => report.hold_ending(line.into()),
                _ => report.add_finding(line.into()),
            }
        }
        name_told(told.map(String::from), ended, true, &mut report);
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), after, "{label}");
        assert_eq!(report.faults, [git.clone()], "{label}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(report.exit, 4, "{label}");
    }
}

#[test]
fn a_told_stop_with_no_other_ending_ends_the_call_with_exit_5() {
    for (label, told, no_error, exit, work_stopped, last, expected_kinds, findings, unknown) in [
        ("told is the only ending", Some(TOLD), true, 5, format!("\"work_stopped\":\"{TOLD_LINE}\""), Some(TOLD_LINE),
            vec![StopKind::Told], vec![GIT_TOLD, RAW], true),
        ("an error ends the call", Some(TOLD), false, 0, "\"work_stopped\":null".into(), None, vec![StopKind::Told],
            vec![GIT_TOLD, RAW, TOLD_LINE], true),
        ("not told", None, true, 0, "\"work_stopped\":null".into(), None, vec![], vec![GIT_TOLD], false),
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
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), findings, "{label}");
        assert_eq!(report.total_unknown, unknown, "{label}");
    }
}

#[test]
fn the_told_line_comes_before_the_fault_line() {
    let mut report = Report { faults: vec![ToolFault::new("git", "retry")], exit: 4, ..Report::default() };
    name_told(Some(TOLD.to_owned()), 1, true, &mut report);
    let text = report.text();
    let told = text.find(TOLD_LINE).unwrap();
    let fault = text.find("tool fault: git; slower path: retry").unwrap();
    assert!(told < fault, "{text}");
}
