// codechi:test zut
use crate::{Report, StopKind};
use std::collections::BTreeSet;

const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const BOUND: &str = "the bound passed. cut";
const RUNNER_TOLD: &str = "test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const TING: &str = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";
const SAVE: &str = "store not ready, results not kept: database unavailable";

#[test]
fn complete_ending_says_once_whether_what_finished_is_kept() {
    for (label, kind, line, findings, calls, expected_line, expected_kept, expected_findings) in [
        ("saved after a told stop", Some(StopKind::Told), TOLD, vec![], vec![true],
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.", Some(true), vec![]),
        ("saved after a bound stop", Some(StopKind::Bound), BOUND, vec![], vec![true],
            "the bound passed. cut. What finished is saved.", Some(true), vec![]),
        ("not kept", Some(StopKind::Told), TOLD, vec![], vec![false],
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.", Some(false), vec![]),
        ("a second call with the other outcome leaves one clause", Some(StopKind::Bound), BOUND, vec![RUNNER_TOLD], vec![true, false],
            "the bound passed. cut. What finished is not kept.", Some(false), vec![RUNNER_TOLD]),
        ("a runner or Ting told line in findings is untouched", Some(StopKind::Told), TOLD, vec![RUNNER_TOLD, TING, SAVE], vec![true],
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.", Some(true),
            vec![RUNNER_TOLD, TING, SAVE]),
        ("a displaced core ending line gains the clause", Some(StopKind::Failed), "ran fail  0.50s py:t", vec![BOUND, TOLD], vec![false],
            "ran fail  0.50s py:t", None,
            vec!["the bound passed. cut. What finished is not kept.",
                "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."]),
    ] {
        let mut report = Report {
            stop_kind: kind.into_iter().collect(), stop_line: Some(line.into()), findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        for kept in calls {
            report.complete_ending(kept, 2);
        }
        assert_eq!(report.stop_line.as_deref(), Some(expected_line), "{label}");
        assert_eq!(report.stop_kept, expected_kept, "{label}");
        assert_eq!(report.findings, expected_findings, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(kind), "{label}");
    }
}

#[test]
fn complete_ending_preserves_unknown_output_and_completes_a_displaced_ending() {
    let mut report = Report {
        stop_kind: [StopKind::Bound].into_iter().collect(),
        stop_line: Some(BOUND.into()),
        findings: vec!["unknown test x\nthe bound passed. cut".into()],
        ..Report::default()
    };
    assert_eq!(report.real_stop(StopKind::Failed, "ran fail  0.50s py:t".into()), None);
    report.complete_ending(false, 2);
    assert_eq!(report.stop_line.as_deref(), Some("ran fail  0.50s py:t"));
    assert_eq!(report.findings, [
        "unknown test x\nthe bound passed. cut",
        "the bound passed. cut. What finished is not kept.",
    ]);
}

#[test]
fn complete_ending_says_on_the_refusal_whether_what_finished_is_kept() {
    let no_progress = "2 test runs started, and neither a finished test nor the whole listing of a root was saved.";
    for (label, kept, expected) in [
        ("saved", true, "the bound passed; tests left: py:a/test_x.py::t1 (1). cut. What finished is saved.\npy:b: b listing"),
        ("not kept", false, "the bound passed; tests left: py:a/test_x.py::t1 (1). cut. What finished is not kept.\npy:b: b listing"),
    ] {
        let mut report = Report {
            exit: 4, refusal: Some("the bound passed; tests left: py:a/test_x.py::t1 (1). cut\npy:b: b listing".into()),
            findings: vec![no_progress.into()], ..Report::default()
        };
        report.complete_ending(kept, 2);
        assert_eq!(report.refusal.as_deref(), Some(expected), "{label}");
        assert_eq!(report.findings, [no_progress], "{label}");
    }
}

fn whole(report: &Report) -> (String, String, Option<String>, BTreeSet<StopKind>, Option<bool>, Vec<String>) {
    (report.text(), report.json(), report.stop_line.clone(), report.stop_kind.clone(),report.stop_kept, report.findings.clone())
}

#[test]
fn complete_ending_leaves_a_report_without_a_launched_ending_untouched() {
    for (label, kind, line, launched) in [
        ("no told or bound ending", Some(StopKind::Failed), "ran fail  0.50s py:t", 2),
        ("no stop at all", None, "", 2),
        ("told before any launch", Some(StopKind::Told), TOLD, 0),
        ("bound before any launch", Some(StopKind::Bound), BOUND, 0),
    ] {
        let findings = if launched == 0 { vec![RUNNER_TOLD, BOUND] } else { vec![SAVE, "Ting not ready: gone"] };
        let mut report = Report {
            exit: 5, stop_kind: kind.into_iter().collect(), stop_line: (!line.is_empty()).then(|| line.into()),
            findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        let before = whole(&report);
        for kept in [true, false] {
            report.complete_ending(kept, launched);
            assert_eq!(whole(&report), before, "{label} {kept}");
        }
    }
}
