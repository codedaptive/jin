// codechi:test zit
mod stand_ins;
use cjin_ting::{NotReady, TingError::*};
use stand_ins::{ran, Question::*, Repo};
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn prove_asks_ting_once_at_the_start() {
    for (plan, ready) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        if !ready {
            repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
        }
        let (report, result) = repo.prove("zut", None, plan, false);
        result.unwrap();
        assert_eq!(report.exit, 0, "{}", report.text());
        assert_eq!(repo.ready_calls.load(Relaxed), 1, "plan={plan}, ready={ready}");
        assert_eq!(report.wide.is_some(), !ready, "plan={plan}, ready={ready}");
        if !ready {
            assert_eq!(repo.later_calls.load(Relaxed), 0, "plan={plan}");
        }
    }
}

#[test]
fn proven_never_asks_ting() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", None, false, false).1.unwrap();
    repo.ting_forbidden = true;
    for level in ["zut", "rit"] {
        repo.proven(level, None).1.unwrap();
    }
}

#[test]
fn proven_does_not_add_zone_claims_to_a_root_failure() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("rit", None, false, false).1.unwrap();
    let test = "py:top/test_all.py::test_other";
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test, key: "other", rows: &[], duration_ms: 1, platform: "",
        outcome: "fail", output: "failure", caller: "", group: None,
    }]).unwrap();
    repo.ting_forbidden = true;
    let (report, result) = repo.proven("rit", None);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains(test) && line.contains("stored fail for the code now")), "{}", report.text());
}

#[test]
fn stops_do_not_start_a_wide_proof() {
    let bound = "ccting status was stopped at the bound --within gave this invocation";
    let signal = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";
    let mut failures = Vec::new();
    for (question, error, expected) in [
        (Fresh, NotReady(NotReady::Failed(bound.into())), 4),
        (Fresh, NotReady(NotReady::Failed(signal.into())), 5),
        (Reach("a/src.py"), Other("ccting reach was ended because Jin was told to stop, ...".into()), 5),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.ting_fails = Some((question, error));
        let (report, result) = repo.prove("zut", None, false, false);
        let ended = result.as_ref().is_ok_and(|proved| report.exit == expected && proved.launched == 0);
        let bound_fault = report.faults.iter().any(|fault| fault.reason == "no-progress");
        let bound_refusal = report.refusal.as_deref().is_some_and(|line| {
            line.contains("the bound passed before the first test could be launched; 0 test runs started")
                && line.contains(bound)
        });
        if !ended || !report.ran.is_empty() || report.wide.is_some()
            || (expected == 4 && (!bound_fault || !bound_refusal)) {
            failures.push(format!("{expected:?}: {result:?} {}", report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn placement_stop_keeps_the_walk_report() {
    let stop = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
    let mut failures = Vec::new();
    for (file, fault, error, exit, refusal, stopped) in [
        ("a/src.py", true, Other(stop.into()), 4, Some("py:b: b listing"), true),
        ("a/src.py", false, Other(stop.into()), 5, None, true),
    ] {
        let mut repo = Repo::new();
        repo.edit(file, "2");
        if fault {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
        }
        repo.placement_error = Some(error);
        let (report, result) = repo.prove("zut", None, false, false);
        let kept = match refusal {
            Some(token) => report.refusal.as_deref().is_some_and(|line| line.contains(token)),
            None => report.refusal.is_none(),
        };
        if result.is_err() || report.exit != exit || report.wide.is_some() || !kept
            || report.findings.iter().any(|line| line == stop) != stopped {
            failures.push(format!("{file} fault={fault}: expected exit {exit}, got {}; wide {:?}; {result:?} {}", report.exit, report.wide, report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn placement_bound_keeps_the_attempt_fault() {
    let bound = "ccting placement was stopped at the bound --within gave this invocation";
    let mut failures = Vec::new();
    for fault in [true, false] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        if fault {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
        }
        repo.placement_error = Some(Other(bound.into()));
        let (report, result) = repo.prove("zut", None, false, false);
        let kept = report.faults.iter().any(|item| item.reason == "listing-timeout");
        let no_progress = report.faults.iter().any(|item| item.reason == "no-progress");
        let ended = result.as_ref().is_ok_and(|proved| proved.launched == 0);
        let refusal = report.refusal.as_deref().is_some_and(|line| {
            line.contains("the bound passed before the first test could be launched; 0 test runs started")
        });
        if !ended || report.exit != 4 || report.wide.is_some() || !report.ran.is_empty()
            || kept != fault || !no_progress || report.faults.len() != if fault { 2 } else { 1 } || !refusal {
            failures.push(format!("fault={fault}: expected exit 4, got {}; {result:?}; faults {:?}; refusal {:?}; {}", report.exit, report.faults, report.refusal, report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn wide_zut_skips_untouched_zone_declarations() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
    assert!(!repo.requested_blobs.lock().unwrap().contains(&repo.states["b/test_b.py"]));
}

#[test]
fn wide_keeps_a_declared_level_above_the_asked_one() {
    let mut failures = Vec::new();
    for zone in [None, Some("a")] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.states.insert("a/test_high.py".into(), "1".into());
        repo.base.insert("a/test_high.py".into(), "1".into());
        repo.declared.push(("a/test_high.py".into(), "rit".into()));
        repo.outcomes.insert("py:a/test_high.py::test_high".into(), "pass".into());
        repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
        let (report, result) = repo.prove("zit", zone, false, false);
        let ran = ran(&report);
        if result.is_err() || report.wide.is_none() || ran.contains(&"py:a/test_high.py::test_high".to_string())
            || !ran.contains(&"py:a/test_two.py::test_two".to_string()) {
            failures.push(format!("zone {zone:?}: ran {ran:?}; {result:?}; {}", report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn wide_reports_an_unlisted_level_from_the_file() {
    let mut repo = Repo::new();
    repo.edit("a/test_one.py", "2");
    repo.texts.insert("a/test_one.py".into(), "# codechi:test unit\n".into());
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(report.findings.iter().any(|line| line.contains("a/test_one.py declares level unit, which jin.toml does not list")));
    assert!(ran(&report).contains(&"py:a/test_one.py::test_one".into()));
    assert_eq!(repo.later_calls.load(Relaxed), 0);
}

#[test]
fn wide_results_hold_on_the_zone_hash() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (first, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert_eq!(first.ran.len(), 2);
    for test in first.ran {
        assert!(test.rows.iter().any(|row| row.kind == cjin_rows::NODE && row.name == "zone:a"));
    }
    let (second, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(second.ran.is_empty(), "{}", second.text());
    assert_eq!(second.held + second.answered.len(), 2);
}

#[test]
fn repository_test_covers_even_the_untouched_zone() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    assert_eq!(report.wide.as_deref(), Some("full set, Ting not installed"));
    assert!(ran(&report).contains(&"py:a/test_three.py::test_three".into()));
    let top = report.ran.iter().find(|test| test.case.id == "py:top/test_all.py::test_all").unwrap();
    let zones: Vec<_> = top.rows.iter().filter(|r| r.kind == cjin_rows::NODE).map(|r| r.name.as_str()).collect();
    assert_eq!(zones, ["zone:a", "zone:b"]);
    assert!(!report.text().contains("through its interface"));
}
