// codechi:test zut
use crate::{Report, StopKind};
use std::collections::BTreeSet;

const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const BOUND: &str = "the bound passed. cut";
const TOLD_ZERO: &str = "Jin was told to stop; it ended 0 runs and launched nothing more.";
const BOUND_ZERO: &str = "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started.";
const RUNNER_TOLD: &str = "test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const TING: &str = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";
const SAVE: &str = "store not ready, results not kept: database unavailable";

#[test]
fn complete_ending_says_once_whether_what_finished_is_kept() {
    for (label, kind, line, findings, calls, expected_line, expected_kept, expected_findings) in [
        ("saved after a told stop", Some(StopKind::Told), TOLD, vec![], vec![Some(true)],
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.", Some(true), vec![]),
        ("saved after a bound stop", Some(StopKind::Bound), BOUND, vec![], vec![Some(true)],
            "the bound passed. cut. What finished is saved.", Some(true), vec![]),
        ("not kept", Some(StopKind::Told), TOLD, vec![], vec![Some(false)],
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.", Some(false), vec![]),
        ("a second call with the other outcome leaves one clause", Some(StopKind::Bound), BOUND, vec![RUNNER_TOLD], vec![Some(true), Some(false)],
            "the bound passed. cut. What finished is not kept.", Some(false), vec![RUNNER_TOLD]),
        ("a runner or Ting told line in findings is untouched", Some(StopKind::Told), TOLD, vec![RUNNER_TOLD, TING, SAVE], vec![Some(true)],
            "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.", Some(true),
            vec![RUNNER_TOLD, TING, SAVE]),
        ("finding bodies are not endings", Some(StopKind::Failed), "ran fail  0.50s py:t", vec![BOUND, TOLD], vec![Some(false)],
            "ran fail  0.50s py:t", None, vec![BOUND, TOLD]),
        ("told with a saved result", Some(StopKind::Told), TOLD_ZERO, vec![], vec![Some(true)],
            "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved.", Some(true), vec![]),
        ("told with a lost result", Some(StopKind::Told), TOLD_ZERO, vec![], vec![Some(false)],
            "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is not kept.", Some(false), vec![]),
        ("bound with a saved receipt", Some(StopKind::Bound), BOUND_ZERO, vec![], vec![Some(true)],
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. What finished is saved.",
            Some(true), vec![]),
        ("bound with a lost receipt", Some(StopKind::Bound), BOUND_ZERO, vec![], vec![Some(false)],
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. What finished is not kept.",
            Some(false), vec![]),
    ] {
        let mut report = Report {
            stop_kind: kind.into_iter().collect(), stop_line: Some(line.into()), findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        for kept in calls {
            report.complete_ending(kept);
            assert_eq!(report.receipt_written, kept, "{label} {kept:?}");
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
    report.complete_ending(Some(false));
    assert_eq!(report.stop_line.as_deref(), Some("ran fail  0.50s py:t"));
    assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [
        "unknown test x\nthe bound passed. cut",
        "the bound passed. cut. What finished is not kept.",
    ]);
}

macro_rules! complete_ending_body_rows {
    ($($name:ident: ($body:expr, $refusal:expr, $kept:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let body = $body;
            let mut report = Report { exit: 4, ..Report::default() };
            if $refusal {
                report.refusal = Some(body.into());
            } else {
                report.findings.push(body.into());
            }
            report.complete_ending(Some($kept));
            let text = report.text();
            let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
            if $refusal {
                assert_eq!(report.refusal.as_deref(), Some(body));
                assert!(text.contains(&format!("refused: {body}")), "{text}");
                assert_eq!(json["refusal"], body);
            } else {
                assert_eq!(report.findings, [body]);
                assert!(text.contains(&format!("finding: {body}")), "{text}");
                assert_eq!(json["findings"], serde_json::json!([body]));
            }
        })+
    };
}

complete_ending_body_rows! {
    finding_bound_prefix_saved: ("the bound passed. program output", false, true),
    finding_told_prefix_lost: ("Jin was told to stop; program output", false, false),
    finding_multiline_bound_prefix_lost: ("the bound passed. program output\nsecond line", false, false),
    refusal_multiline_told_prefix_saved: ("Jin was told to stop; program output\nsecond line", true, true),
}

#[test]
fn complete_ending_does_not_overwrite_an_unkept_ending() {
    let mut report = Report {
        receipt_written: Some(false), stop_kind: BTreeSet::from([StopKind::Told]),
        stop_line: Some(format!("{TOLD} What finished is not kept.")), stop_kept: Some(false),
        findings: vec!["the bound passed. cut. What finished is not kept.".into(), RUNNER_TOLD.into()], ..Report::default()
    };
    report.complete_ending(Some(true));
    assert_eq!(report.receipt_written, Some(false));
    assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."));
    assert_eq!(report.stop_kept, Some(false));
    assert_eq!(report.findings, ["the bound passed. cut. What finished is not kept.", RUNNER_TOLD]);
}

#[test]
fn complete_ending_leaves_refusal_body_unchanged() {
    let no_progress = "2 test runs started, and neither a finished test nor the whole listing of a root was saved.";
    for (label, kept, expected) in [
        ("saved", true, "the bound passed; tests left: py:a/test_x.py::t1 (1). cut\npy:b: b listing"),
        ("not kept", false, "the bound passed; tests left: py:a/test_x.py::t1 (1). cut\npy:b: b listing"),
    ] {
        let mut report = Report {
            exit: 4, refusal: Some("the bound passed; tests left: py:a/test_x.py::t1 (1). cut\npy:b: b listing".into()),
            findings: vec![no_progress.into()], ..Report::default()
        };
        report.complete_ending(Some(kept));
        assert_eq!(report.receipt_written, Some(kept), "{label}");
        assert_eq!(report.refusal.as_deref(), Some(expected), "{label}");
        assert_eq!(report.findings, [no_progress], "{label}");
    }
}

#[test]
fn any_not_kept_outcome_wins_and_otherwise_the_set_one_is_taken() {
    const SAVED: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    const UNKEPT: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
    for (carried, now, expected, expected_line) in [
        (None, None, None, TOLD),
        (None, Some(true), Some(true), SAVED),
        (None, Some(false), Some(false), UNKEPT),
        (Some(true), None, Some(true), SAVED),
        (Some(true), Some(true), Some(true), SAVED),
        (Some(true), Some(false), Some(false), UNKEPT),
        (Some(false), None, Some(false), UNKEPT),
        (Some(false), Some(true), Some(false), UNKEPT),
        (Some(false), Some(false), Some(false), UNKEPT),
    ] {
        let mut report = Report {
            receipt_written: carried, stop_kind: BTreeSet::from([StopKind::Told]), stop_line: Some(TOLD.into()), ..Report::default()
        };
        report.complete_ending(now);
        assert_eq!(report.receipt_written, expected, "{carried:?} then {now:?}");
        assert_eq!(report.stop_line.as_deref(), Some(expected_line), "{carried:?} then {now:?}");
        assert_eq!(report.stop_kept, expected, "{carried:?} then {now:?}");
    }
}

#[test]
fn a_stop_line_added_after_a_lost_save_says_once_that_it_is_not_kept() {
    let mut report = Report {
        stop_kind: BTreeSet::from([StopKind::Told]), stop_line: Some(TOLD.into()),
        findings: vec!["the bound passed; tests left: py:z/test_a.py::test_a (1). What finished is not kept.".into(), TOLD.into()],
        receipt_written: Some(false), ..Report::default()
    };
    for call in ["first call", "second call"] {
        report.complete_ending(Some(true));
        assert_eq!(report.stop_line.as_deref(),
            Some("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept."), "{call}");
        assert_eq!(report.findings, [
            "the bound passed; tests left: py:z/test_a.py::test_a (1). What finished is not kept.",
            TOLD,
        ], "{call}");
        assert_eq!(report.receipt_written, Some(false), "{call}");
        assert_eq!(report.stop_kept, Some(false), "{call}");
    }
}

fn whole(report: &Report) -> (String, String, Option<String>, BTreeSet<StopKind>, Option<bool>, Vec<String>) {
    (report.text(), report.json(), report.stop_line.clone(), report.stop_kind.clone(),report.stop_kept, report.findings.clone())
}

#[test]
fn complete_ending_without_an_outcome_leaves_the_text_untouched() {
    const UNSTARTED: &str = "0 test runs started, and neither a finished test nor the whole listing of a root was saved.";
    for (label, kind, line, findings, calls) in [
        ("no told or bound ending", Some(StopKind::Failed), "ran fail  0.50s py:t", vec![SAVE, "Ting not ready: gone"],
            vec![None, Some(true), Some(false)]),
        ("no stop at all", None, "", vec![SAVE, "Ting not ready: gone"], vec![None, Some(true), Some(false)]),
        ("told with no outcome", Some(StopKind::Told), TOLD_ZERO, vec![UNSTARTED], vec![None]),
        ("bound with no outcome", Some(StopKind::Bound), BOUND_ZERO, vec![UNSTARTED], vec![None]),
        ("a displaced bound finding with no outcome", Some(StopKind::Failed), "ran fail  0.50s py:t", vec![BOUND], vec![None]),
    ] {
        let mut report = Report {
            exit: 5, stop_kind: kind.into_iter().collect(), stop_line: (!line.is_empty()).then(|| line.into()),
            findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        let before = whole(&report);
        for kept in calls {
            report.complete_ending(kept);
            assert_eq!(report.receipt_written, kept, "{label} {kept:?}");
            assert_eq!(whole(&report), before, "{label} {kept:?}");
        }
    }
}
