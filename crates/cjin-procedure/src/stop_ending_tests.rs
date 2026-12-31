// codechi:test zut
use crate::stop_ending::stop_ending;
use cjin_report::{LateFault, Report, StopKind};
use std::collections::BTreeSet;
use std::time::Instant;

#[test]
fn stop_keeps_prior_faults_in_order() {
    let listing = cjin_cases::ToolFault::new("listing-timeout", "retry listing");
    let progress = cjin_cases::ToolFault::new("no-progress", "a longer --within, or none");
    let late = LateFault { fault: cjin_cases::ToolFault::new("wait-error", "retry"), met: Instant::now() };
    for (stop, expected, late_faults) in [
        (StopKind::Bound, vec![listing.clone(), progress], vec![]),
        (StopKind::Told, vec![listing.clone()], vec![]),
        (StopKind::Told, vec![listing.clone(), late.fault.clone()], vec![late.clone()]),
    ] {
        let mut report = Report { faults: vec![listing.clone()], ..Report::default() };
        for fault in &late_faults {
            report.add_late_fault(fault.clone());
        }
        stop_ending(stop, "placement stopped", &[], 0, 0, false, &mut report);
        assert_eq!(report.faults, expected);
        assert_eq!(report.late_faults, late_faults);
    }
}

macro_rules! fresh_bound_total_rows {
    ($($name:ident: ($roots:expr, $unknown:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report::default();
            stop_ending(StopKind::Bound, "cut", &$roots, 0, 0, false, &mut report);
            assert_eq!(report.total_unknown, $unknown);
            let text = report.text();
            if $unknown {
                assert!(text.contains("how many tests there are is not yet known"), "{text}");
                assert!(!text.contains("0 tests"), "{text}");
            }
        })+
    };
}

fresh_bound_total_rows! {
    bound_unlisted_root_has_unknown_total: (vec!["pytest:tests".into()], true),
    bound_nothing_left_keeps_known_total: (Vec::<String>::new(), false),
}

fn left_test() -> cjin_cases::TestCase {
    let node = "a/test_one.py::test_cut".to_string();
    cjin_cases::TestCase { id: format!("py:{node}"), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node } }
}

macro_rules! passed_over_rows {
    ($($name:ident: $saved:literal, $launched:literal, $exit:literal, $faults:expr, $expected_faults:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report { pending: vec![(left_test(), vec![])], faults: $faults, ..Report::default() };
            stop_ending(StopKind::PassedOver, "", &[], $launched, 0, $saved, &mut report);
            let text = report.text();
            assert_eq!(report.exit, $exit, "{text}");
            assert_eq!(report.faults, $expected_faults, "{text}");
            assert!(!text.contains("the bound passed"), "{text}");
            if $saved {
                let line = report.stop_line.iter().chain(report.shown_findings())
                    .find(|line| line.starts_with("the time left did not fit the tests left"))
                    .map(String::as_str).unwrap_or("");
                assert!(line.starts_with("the time left did not fit the tests left"), "{text}");
                assert!(line.contains("tests left: py:a/test_one.py::test_cut (1)"), "{text}");
                assert_eq!(report.stop_kind, BTreeSet::from([StopKind::PassedOver]), "{text}");
            } else {
                assert!(!text.contains("refused:"), "{text}");
                assert!(report.refusal.is_none(), "{text}");
                let first: Vec<cjin_cases::ToolFault> = $expected_faults;
                let last = format!("tool fault: {}; slower path: {}", first[0].reason, first[0].slower_path);
                assert_eq!(text.lines().last(), Some(last.as_str()), "{text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress" && fault.slower_path == "a longer --within, or none"), "{text}");
                assert!(text.contains("tool fault: no-progress; slower path: a longer --within, or none"), "{text}");
                let line = text.lines().find(|line| line.contains("the time left did not fit the tests left")).unwrap_or("");
                assert!(line.contains("tests left: py:a/test_one.py::test_cut (1)"), "{text}");
                assert!(!line.contains("0 test runs started"), "{text}");
                let pass_over = text.find("the time left did not fit the tests left").unwrap();
                let no_progress = text.find("0 test runs started, and neither a finished test nor the whole listing of a root was saved.").unwrap();
                assert!(pass_over < no_progress, "{text}");
            }
        })+
    };
}

passed_over_rows! {
    passed_over_with_nothing_saved: false, 0, 4, vec![],
        vec![cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")],
    passed_over_after_saved_progress: true, 1, 5, vec![], vec![],
    passed_over_after_saved_progress_with_prior_fault: true, 1, 4,
        vec![cjin_cases::ToolFault::new("listing-timeout", "retry listing")],
        vec![cjin_cases::ToolFault::new("listing-timeout", "retry listing")],
    passed_over_with_nothing_saved_and_prior_fault: false, 0, 4,
        vec![cjin_cases::ToolFault::new("listing-timeout", "retry listing")],
        vec![cjin_cases::ToolFault::new("listing-timeout", "retry listing"),
             cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")],
}

#[test]
fn passed_over_with_an_earlier_refusal_keeps_both_lines() {
    let mut report = Report {
        refusal: Some("an earlier refusal line".into()),
        pending: vec![(left_test(), vec![])],
        ..Report::default()
    };
    stop_ending(StopKind::PassedOver, "", &[], 0, 0, false, &mut report);
    assert_eq!(report.refusal.as_deref(), Some("an earlier refusal line"));
    assert!(report.shown_findings().any(|line| line.starts_with("the time left did not fit the tests left")), "{}", report.text());
    assert_eq!(report.exit, 4);
}

macro_rules! prior_cause_rows {
    ($($name:ident: $stop:expr, $kept:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report {
                findings: vec!["a cause line met before the pass-over".into()],
                held_endings: vec![(1, "the bound passed. prior".into())],
                refusal_endings: vec![(None, "Jin was told to stop; prior".into())],
                pending: vec![(left_test(), vec![])],
                ..Report::default()
            };
            stop_ending($stop, "", &[], 0, 0, false, &mut report);
            assert_eq!(report.findings.iter().any(|line| line == "a cause line met before the pass-over"), $kept);
            assert_eq!(report.text().contains("a cause line met before the pass-over"), $kept);
            assert_eq!(report.shown_findings().any(|line| line == "the bound passed. prior"), $kept);
            assert_eq!(!report.refusal_endings.is_empty(), $kept);
        })+
    };
}

prior_cause_rows! {
    passed_over_before_launch_keeps_prior_cause: StopKind::PassedOver, true,
    bound_before_launch_clears_prior_cause: StopKind::Bound, false,
}

#[test]
fn bound_before_launch_keeps_answers_and_an_unknown_total() {
    let answer = cjin_report::Answer { outcome: "pass".into(), result_id: "stored".into(), message: String::new(), reason: None };
    let mut report = Report {
        answered: vec![(left_test(), answer)], held: 2, inventory: 3, total_unknown: true, ..Report::default()
    };
    stop_ending(StopKind::Bound, "cut", &["py:b".into()], 0, 0, false, &mut report);
    assert_eq!(report.answered.len(), 1);
    assert_eq!(report.answered[0].1.result_id, "stored");
    assert_eq!(report.held, 2);
    assert_eq!(report.inventory, 3);
    assert!(report.total_unknown);
}

macro_rules! bounded_stop_rows {
    ($($name:ident: ($roots:expr, $launched:expr, $expected:expr, $cause:expr, $earlier:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let earlier: Option<&str> = $earlier;
            let mut bounded = Report {
                total_unknown: true, inventory: 1, not_run: vec!["zone:a rit: not run; zut failed.".into()],
                refusal: earlier.map(String::from),
                pending: vec![(left_test(), vec!["the bound passed".into()])], ..Report::default()
            };
            stop_ending(StopKind::Bound, "status was stopped at the bound", &$roots, $launched, 0, false, &mut bounded);
            assert_eq!(bounded.exit, 4);
            assert_eq!(cjin_report::finish::exit_code(&bounded), 4);
            assert_eq!(bounded.faults, [cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")]);
            assert_eq!(bounded.refusal.as_deref(), earlier);
            assert_eq!(bounded.shown_findings().map(String::as_str).collect::<Vec<_>>(), [$expected, $cause]);
            let text = bounded.text();
            if earlier.is_none() {
                assert!(!text.contains("refused:"), "{text}");
            }
            assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{text}");
            assert_eq!(bounded.stop_line, None);
            assert_eq!(bounded.stop_kind, BTreeSet::new());
            let pending: Vec<&str> = bounded.pending.iter().map(|(case, _)| case.id.as_str()).collect();
            assert_eq!(bounded.not_run, ["zone:a rit: not run; zut failed."]);
            assert_eq!(pending, ["py:a/test_one.py::test_cut"]);
            assert_eq!(bounded.inventory, 1);
            assert!(bounded.total_unknown);
        })+
    };
}

const NONE_STARTED: &str = "0 test runs started, and neither a finished test nor the whole listing of a root was saved.";
const TWO_STARTED: &str = "2 test runs started, and neither a finished test nor the whole listing of a root was saved.";

bounded_stop_rows! {
    bound_without_unlisted_roots: (Vec::<String>::new(), 0,
        "the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_cut (1). status was stopped at the bound", NONE_STARTED, None),
    bound_names_unlisted_roots: (vec!["py:a".to_string(), "rs:b".to_string()], 0,
        "the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:a, rs:b. status was stopped at the bound", NONE_STARTED, None),
    bound_after_launches_without_a_result: (vec!["py:a".to_string()], 2,
        "the bound passed; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:a. status was stopped at the bound", TWO_STARTED, None),
    bound_with_an_earlier_refusal: (vec!["py:a".to_string()], 2,
        "the bound passed; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:a. status was stopped at the bound", TWO_STARTED, Some("an earlier refusal line")),
}

#[test]
fn a_bound_that_cut_the_ting_wait_with_nothing_left_gives_its_reason() {
    let mut report = Report::default();
    stop_ending(StopKind::Bound, "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state.", &[], 0, 0, false, &mut report);
    assert_eq!(report.exit, 4);
    assert_eq!(report.faults, [cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")]);
    assert_eq!(report.refusal, None);
    assert_eq!(report.findings, ["the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state.", NONE_STARTED]);
}

#[test]
fn a_cut_ting_wait_is_named_once_on_its_own_line_before_the_bound_line() {
    let wait = "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state.";
    let left = "the bound passed before the first test could be launched; roots not listed: py:b.";
    let left_saved = "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started.";
    for (label, kind, exit, saved, before) in [
        ("in the findings", None, 0, false, format!("finding: {wait}\nfinding: {left}\n")),
        ("in the findings after a real stop", Some(StopKind::Failed), 1, false, format!("finding: {wait}\nfinding: {left_saved}\n")),
        ("before the stop line", None, 0, true, format!("finding: {wait}\n")),
        ("in the findings after a kept stop", Some(StopKind::Failed), 1, true, format!("finding: {wait}\nfinding: {left_saved}\n")),
    ] {
        let mut report = Report { stop_line: kind.map(|_| "ran fail t".into()), stop_kind: kind.into_iter().collect(), exit, ..Report::default() };
        stop_ending(StopKind::Bound, wait, &["py:b".to_string()], 0, 0, saved, &mut report);
        let text = report.text();
        assert!(text.contains(&before), "{label}: {text}");
        assert_eq!(text.matches(wait).count(), 1, "{label}: {text}");
        assert_eq!(text.matches("the bound passed").count(), 1, "{label}: {text}");
        if !saved && kind.is_none() {
            let at = |part: &str| text.find(part).unwrap_or_else(|| panic!("{label}: no {part}: {text}"));
            assert!(at(wait) < at(left) && at(left) < at(NONE_STARTED) && at(NONE_STARTED) < at("tool fault: no-progress"), "{label}: {text}");
        }
        if !saved && kind.is_some() {
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [wait, left_saved], "{label}: {text}");
            assert!(report.faults.is_empty(), "{label}: {text}");
            assert_eq!(report.stop_kind, BTreeSet::from_iter(kind), "{label}: {text}");
            assert_eq!(report.stop_line.as_deref(), Some("ran fail t"), "{label}: {text}");
            assert_eq!(report.exit, exit, "{label}: {text}");
        }
        if saved && kind.is_none() {
            assert_eq!(report.stop_line.as_deref(), Some(left_saved), "{label}");
            assert_eq!(text.lines().last(), Some(left_saved), "{label}: {text}");
        }
    }
}

#[test]
fn bound_that_leaves_work_after_a_real_stop_is_a_finding_only() {
    for (label, kind, line, exit, expected_kinds) in [
        ("after failed", Some(StopKind::Failed), Some("ran fail t"), 1, vec![StopKind::Failed]),
        ("after a failed listing", Some(StopKind::Listing), Some("listing failed"), 1, vec![StopKind::Listing]),
        ("after an exit 1 with no stop line", None, None, 1, vec![]),
        ("after a dispute with the exit unset", Some(StopKind::Disputed), Some("py:t is disputed"), 0, vec![StopKind::Disputed]),
    ] {
        let mut report = Report { stop_line: line.map(String::from), stop_kind: kind.into_iter().collect(), exit, ..Report::default() };
        stop_ending(StopKind::Bound, "cut", &["py:b".to_string()], 2, 0, false, &mut report);
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), ["the bound passed; roots not listed: py:b. cut"], "{label}");
        assert!(report.faults.is_empty(), "{label}");
        assert_eq!(report.refusal, None, "{label}");
        assert_eq!(report.stop_line.as_deref(), line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(report.exit, exit, "{label}");
    }
}

#[test]
fn bound_before_launch_preserves_a_stop_and_its_prior_fault() {
    let fault = cjin_cases::ToolFault::new("listing-timeout", "retry listing");
    for (kind, exit) in [(Some(StopKind::Listing), 0), (None, 1)] {
        let mut report = Report {
            stop_kind: kind.into_iter().collect(), exit, faults: vec![fault.clone()], ..Report::default()
        };
        stop_ending(StopKind::Bound, "cut", &["py:b".into()], 0, 0, false, &mut report);
        assert_eq!(report.stop_kind, BTreeSet::from_iter(kind));
        assert_eq!(report.exit, exit);
        assert_eq!(report.faults, [fault.clone()]);
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. cut",
        ]);
    }
}

#[test]
fn bound_before_any_launch_keeps_an_earlier_stop() {
    let mut report = Report {
        total_unknown: true, not_run: vec!["old".into()], stop_line: Some("old stop".into()), stop_kind: BTreeSet::from([StopKind::Listing]),
        exit: 1, ..Report::default()
    };
    stop_ending(StopKind::Bound, "status was stopped at the bound", &[], 0, 0, false, &mut report);
    assert!(report.total_unknown);
    assert_eq!(report.not_run, ["old"]);
    assert_eq!(report.stop_line.as_deref(), Some("old stop"));
    assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Listing]));
    assert_eq!(report.exit, 1);
}

const TOLD_LINE: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";

#[test]
fn a_later_told_or_bound_stop_keeps_the_earlier_stop() {
    for (label, kind, line, exit, stop, expected_kinds, expected_findings) in [
        ("told after failed", StopKind::Failed, "ran fail t", 1, StopKind::Told, vec![StopKind::Failed, StopKind::Told], vec!["told", TOLD_LINE]),
        ("told after listing", StopKind::Listing, "listing failed", 1, StopKind::Told, vec![StopKind::Listing, StopKind::Told], vec!["told", TOLD_LINE]),
        ("told after not proven", StopKind::NotProven, "not proven", 1, StopKind::Told, vec![StopKind::NotProven, StopKind::Told], vec!["told", TOLD_LINE]),
        ("bound after failed", StopKind::Failed, "ran fail t", 1, StopKind::Bound, vec![StopKind::Failed], vec![]),
        ("bound after listing", StopKind::Listing, "listing failed", 1, StopKind::Bound, vec![StopKind::Listing], vec![]),
        ("bound after not proven", StopKind::NotProven, "not proven", 1, StopKind::Bound, vec![StopKind::NotProven], vec![]),
        ("told after bound", StopKind::Bound, "the bound passed. earlier", 5, StopKind::Told, vec![StopKind::Bound, StopKind::Told], vec!["told", TOLD_LINE]),
        ("bound after told", StopKind::Told, "Jin was told to stop; earlier", 5, StopKind::Bound, vec![StopKind::Told], vec![]),
    ] {
        let mut report = Report { stop_line: Some(line.into()), stop_kind: BTreeSet::from([kind]), exit, ..Report::default() };
        let reason = if stop == StopKind::Told { "told" } else { "cut" };
        stop_ending(stop, reason, &[], 3, 1, true, &mut report);
        assert_eq!(report.stop_line.as_deref(), Some(line), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(report.exit, exit, "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected_findings, "{label}");
        assert_eq!(report.total_unknown, stop == StopKind::Told, "{label}");
    }
}

#[test]
fn a_bound_that_leaves_work_is_a_finding_after_an_earlier_stop() {
    for (label, kind, line, exit) in [
        ("after failed", StopKind::Failed, "ran fail t", 1),
        ("after listing", StopKind::Listing, "listing failed", 1),
        ("after told", StopKind::Told, "Jin was told to stop; earlier", 5),
    ] {
        let mut report = Report { stop_line: Some(line.into()), stop_kind: BTreeSet::from([kind]), exit, ..Report::default() };
        stop_ending(StopKind::Bound, "cut", &["py:b".to_string()], 3, 0, true, &mut report);
        assert_eq!(report.stop_line.as_deref(), Some(line), "{label}");
        assert_eq!(report.exit, exit, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([kind, StopKind::Bound]), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), ["the bound passed; roots not listed: py:b. cut"], "{label}");
        assert!(report.total_unknown, "{label}");
    }
}

#[test]
fn bound_without_work_after_an_earlier_stop_keeps_its_reason() {
    for (label, kind, line, exit, expected_exit, expected_findings) in [
        ("after failed keeps exit 1", Some(StopKind::Failed), Some("ran fail t"), 1, 1, vec!["status was stopped at the bound"]),
        ("after listing keeps exit 1", Some(StopKind::Listing), Some("listing failed"), 1, 1, vec!["status was stopped at the bound"]),
        ("after an exit 1 with no stop line keeps exit 1", None, None, 1, 1, vec!["status was stopped at the bound"]),
        ("after a dispute leaves exit unset and the call exits 1", Some(StopKind::Disputed),
            Some("zone:a zut: the store refused its receipt: py:t is disputed: a run of the same code did not pass."), 0, 0, vec!["status was stopped at the bound"]),
        ("after told with no work left says nothing", Some(StopKind::Told), Some("Jin was told to stop; earlier"), 5, 5, vec![]),
        ("after bound with no work left says nothing", Some(StopKind::Bound), Some("the bound passed. earlier"), 5, 5, vec![]),
    ] {
        let disputed = kind == Some(StopKind::Disputed);
        let mut report = Report {
            stop_line: line.map(String::from), stop_kind: kind.into_iter().collect(), exit, disputed_receipt: disputed, ..Report::default()
        };
        stop_ending(StopKind::Bound, "status was stopped at the bound", &[], 2, 0, false, &mut report);
        if disputed {
            assert_ne!(report.exit, 4, "{label}");
            assert_eq!(cjin_report::finish::exit_code(&report), 1, "{label}");
        }
        assert_eq!(report.exit, expected_exit, "{label}");
        assert!(report.faults.is_empty(), "{label}");
        assert_eq!(report.refusal, None, "{label}");
        assert_eq!(report.stop_line.as_deref(), line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(kind), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected_findings, "{label}");
    }
}

#[test]
fn told_and_a_bound_that_saved_nothing_keep_the_first_met() {
    let no_progress = cjin_cases::ToolFault::new("no-progress", "a longer --within, or none");
    let told_line = "Jin was told to stop; it ended 1 run and launched nothing more.";
    for (label, first, exit, faults, stop_line, expected_kinds, findings) in [
        ("told then bound", StopKind::Told, 5, vec![], Some(told_line), vec![StopKind::Told], vec!["told"]),
        ("bound then told", StopKind::Bound, 4, vec![no_progress.clone()], None, vec![], vec!["cut", NONE_STARTED, "told", told_line]),
    ] {
        let mut report = Report::default();
        for stop in if first == StopKind::Told { [StopKind::Told, StopKind::Bound] } else { [StopKind::Bound, StopKind::Told] } {
            let reason = if stop == StopKind::Told { "told" } else { "cut" };
            stop_ending(stop, reason, &[], 0, 1, false, &mut report);
        }
        assert_eq!(report.exit, exit, "{label}");
        assert_eq!(report.faults, faults, "{label}");
        assert_eq!(report.refusal, None, "{label}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), findings, "{label}");
    }
}

#[test]
fn told_after_a_tool_fault_exits_4_with_the_fault_kept() {
    let listing = cjin_cases::ToolFault::new("listing-timeout", "a longer [limits] build");
    for (label, launched, saved) in [("before any launch", 0, false), ("after launches", 2, true)] {
        let mut report = Report { faults: vec![listing.clone()], ..Report::default() };
        stop_ending(StopKind::Told, "told", &[], launched, 1, saved, &mut report);
        assert_eq!(report.exit, 4, "{label}");
        assert_eq!(report.faults, [listing.clone()], "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(TOLD_LINE), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Told]), "{label}");
    }
}

#[test]
fn bound_after_saved_progress_is_work_left() {
    let mut report = Report {
        not_run: vec!["zone:a rit: not run; zut failed.".into()],
        pending: vec![(left_test(), vec!["the bound passed".into()])], ..Report::default()
    };
    stop_ending(StopKind::Bound, "status was stopped at the bound", &["py:b".to_string()], 0, 0, true, &mut report);
    assert_eq!(report.exit, 5);
    assert!(report.faults.is_empty());
    assert_eq!(report.refusal, None);
    assert!(report.total_unknown);
    assert_eq!(report.stop_line.as_deref(), Some("the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:b; 0 test runs started. status was stopped at the bound"));
    assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Bound]));
    assert_eq!(report.not_run, ["zone:a rit: not run; zut failed."]);
    let pending: Vec<&str> = report.pending.iter().map(|(case, _)| case.id.as_str()).collect();
    assert_eq!(pending, ["py:a/test_one.py::test_cut"]);
}

#[test]
fn bound_line_names_the_tests_left_then_their_count() {
    let case = |node: &str| cjin_cases::TestCase { id: format!("py:{node}"), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: node.into() } };
    let two = vec![(case("a/test_x.py::t1"), vec![]), (case("a/test_x.py::t2"), vec![]), (case("a/test_x.py::t1"), vec![])];
    let py_b = || vec!["py:b".to_string()];
    for (label, pending, roots, launched, saved, line, exit) in [
        ("two left after launches, one listed twice", two, py_b(), 3, true,
            Some("the bound passed; tests left: py:a/test_x.py::t1, py:a/test_x.py::t2 (2); roots not listed: py:b. cut"), 5),
        ("none left after launches", vec![], py_b(), 3, true, Some("the bound passed; roots not listed: py:b. cut"), 5),
        ("none left before any launch", vec![], py_b(), 0, true,
            Some("the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. cut"), 5),
        ("nothing named after launches", vec![], vec![], 3, true, None, 0),
        ("no progress after launches, nothing named", vec![], vec![], 2, false, None, 4),
    ] {
        let mut report = Report { pending, ..Report::default() };
        stop_ending(StopKind::Bound, "cut", &roots, launched, 0, saved, &mut report);
        assert_eq!(report.stop_line.as_deref(), line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(line.map(|_| StopKind::Bound)), "{label}");
        assert_eq!(report.refusal, None, "{label}");
        assert_eq!(report.exit, exit, "{label}");
    }
}

#[test]
fn told_stop_ends_with_the_stop_line_and_exit_5() {
    let reason = "ended because Jin was told to stop";
    let mut report = Report { not_run: vec!["old".into()], ..Report::default() };
    stop_ending(StopKind::Told, reason, &["py:a".to_string()], 0, 0, false, &mut report);
    assert_eq!(report.stop_line.as_deref(), Some("Jin was told to stop; it ended 0 runs and launched nothing more."));
    assert_eq!(report.findings, [reason]);
    assert_eq!(report.exit, 5);
    assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Told]));
    assert!(report.total_unknown);
    assert_eq!(report.not_run, ["old"]);
    assert_eq!(report.refusal, None);
}

#[test]
fn told_stop_after_launches_keeps_the_work_left_and_exits_5() {
    let reason = "ended because Jin was told to stop";
    for (ended, line) in [
        (1, "Jin was told to stop; it ended 1 run and launched nothing more."),
        (3, "Jin was told to stop; it ended 3 runs and launched nothing more."),
    ] {
        let mut report = Report { pending: vec![(left_test(), vec!["told to stop".into()])], ..Report::default() };
        stop_ending(StopKind::Told, reason, &[], 2, ended, false, &mut report);
        assert_eq!(report.exit, 5, "{ended}");
        assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Told]), "{ended}");
        assert!(report.faults.is_empty(), "{ended}");
        assert_eq!(report.refusal, None, "{ended}");
        assert!(report.total_unknown, "{ended}");
        assert_eq!(report.stop_line.as_deref(), Some(line));
        let pending: Vec<&str> = report.pending.iter().map(|(case, _)| case.id.as_str()).collect();
        assert_eq!(pending, ["py:a/test_one.py::test_cut"], "{ended}");
    }
}
