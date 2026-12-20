// codechi:test rit
mod stand_ins;
use cjin_ting::{NotReady, NotYetWhy::*, Note, TingError::*};
use stand_ins::{ran, Question::*, Repo};
use std::sync::atomic::Ordering::Relaxed;

fn slower_path_ting_case(which: &str) {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    match which {
        "ready check" => repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing))),
        "placement" => repo.placement_error = Some(TooOld("0.9".into())),
        "ready" => {},
        _ => unreachable!(),
    }
    let clock = std::sync::atomic::AtomicU64::new(13);
    let (report, result) = repo.prove_picked_on_clock(&clock);
    result.unwrap();
    assert!(report.faults.is_empty(), "{which}");
    assert_ne!(report.exit, 4, "{which}");
    let expected = if which == "ready" { vec![] } else { vec![cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::TingNotReady, met: std::time::Duration::from_secs(13),
    }] };
    assert_eq!(report.slower_paths, expected, "{which}");
}

macro_rules! slower_path_ting_rows {
    ($($name:ident: $which:literal),+ $(,)?) => {
        $(#[test] fn $name() { slower_path_ting_case($which); })+
    };
}

slower_path_ting_rows! {
    slower_path_ting_at_ready: "ready check",
    slower_path_ting_at_placement: "placement",
    slower_path_ting_ready: "ready",
}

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
fn wide_reason_in_proof_and_plan() {
    for plan in [false, true] {
        for (start, placement, expected) in [
            (Some((Fresh, NotReady(NotReady::Silent(10)))), None, Some("Ting did not answer within 10 s")),
            (None, Some(TooOld("0.9".into())), Some("Ting 0.9 is too old")),
            (None, None, None),
        ] {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = start;
            repo.placement_error = placement;
            let (report, result) = repo.prove("zut", None, plan, false);
            result.unwrap();
            assert_eq!(report.wide.as_deref(), expected, "plan={plan}");
            assert_eq!(report.exit, 0, "{}", report.text());
            if plan {
                assert!(report.ran.is_empty());
            } else if repo.placement_error.is_some() {
                assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
            }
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
fn ting_restart_keeps_what_the_attempt_met() {
    let mut failures = Vec::new();
    for (name, failing, exit) in [("B1", false, 4), ("B2", true, 1)] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        repo.base.insert("c/src.rs".into(), "1".into());
        repo.edit("c/src.rs", "2");
        repo.states.insert("c/test_c.py".into(), "1".into());
        repo.base.insert("c/test_c.py".into(), "1".into());
        repo.declared.push(("c/test_c.py".into(), "zut".into()));
        repo.outcomes.insert("py:c/test_c.py::test_c".into(), "pass".into());
        repo.roots.push("c/test_c.py".into());
        repo.zones.push(("c".into(), vec!["c".into()]));
        repo.faulting_once.push("py:b".into());
        repo.notes.push(Note { kind: "unresolved".into(), detail: "a name".into() });
        repo.placement_error = Some(TooOld("0.9".into()));
        if failing {
            repo.outcomes.insert("py:a/test_one.py::test_one".into(), "fail".into());
        }
        let (report, result) = repo.prove("zut", None, false, false);
        let kept = report.faults.iter().any(|fault| fault.reason == "listing-timeout");
        let refusal = report.refusal.as_deref().is_some_and(|line| line.contains("py:b: b listing"));
        let uncovered = report.findings.iter().any(|line| line.contains("c/src.rs: no runner lists tests for it"));
        let ting_finding = report.findings.iter().any(|line| {
            line == "Ting cannot yet tell whether the change reaches a zone's public interface." || line.starts_with("Ting: ")
        });
        if result.is_err() || report.wide.is_none() || !kept || !refusal || !uncovered || ting_finding || report.exit != exit {
            failures.push(format!("{name}: expected exit {exit}, got {}; fault kept={kept}; refusal {:?}; wide {:?}; findings {:?}; {result:?}; {}", report.exit, report.refusal, report.wide, report.findings, report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn not_ready_selects_the_whole_touched_zone() {
    let pending = |why| Some((Fresh, NotReady(NotReady::NotYet(why))));
    let mut failures = Vec::new();
    for (failure, expected) in [
        (pending(Building), "Ting is still building its index"),
        (pending(Queued(3)), "Ting has the index queued at place 3"),
        (pending(Silent(10)), "Ting did not answer within 10 s"),
        (Some((Fresh, NotReady(NotReady::Failed("ccting status failed: invalid JSON".into())))), "Ting failed: ccting status failed: invalid JSON"),
        (Some((Files, Other("invalid file list".into()))), "invalid file list"),
        (Some((Reach("a/src.py"), NotReady(NotReady::Silent(60)))), "Ting did not answer within 60 s"),
        (Some((Fresh, NotReady(NotReady::Incomplete("3 files unparsed".into())))), "Ting's index is incomplete: 3 files unparsed"),
        (Some((Files, NotReady(NotReady::CutShort("grep limit".into())))), "Ting cut its answer short: grep limit"),
        (Some((Reach("a/src.py"), NotReady(NotReady::Incomplete("partial".into())))), "Ting's index is incomplete: partial"),
        (None, "Ting cut its answer short: every try saw a write"),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.ting_fails = failure;
        if repo.ting_fails.is_none() {
            repo.notes.push(Note { kind: "cut-short".into(), detail: "every try saw a write".into() });
        }
        let (report, result) = repo.prove("zut", None, false, false);
        let token = format!("full set, Ting not used: {expected}");
        let text = report.text();
        let size = report.size.as_deref().unwrap_or_default();
        if result.is_err() || report.exit != 0 || report.wide.as_deref() != Some(expected)
            || ran(&report) != ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]
            || !size.contains(&token) || size.contains("a/src.py") || !text.lines().last().unwrap_or_default().contains(&token)
            || text.contains("ccting sync") || text.contains("public interface") {
            failures.push(format!("{expected}: {result:?} {text}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn unreadable_status_at_every_call_goes_wide() {
    let reason = "Ting failed: unrecognised status: {}";
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let error = NotReady(NotReady::Failed("unrecognised status: {}".into()));
    repo.ting_fails = Some((Every, error.clone()));
    repo.placement_error = Some(error);
    let (report, result) = repo.prove("zut", None, false, false);
    let size = report.size.clone().unwrap_or_default();
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_ne!(report.exit, 4, "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(report.wide.as_deref(), Some(reason));
    assert!(size.contains(&format!("full set, Ting not used: {reason}")), "{size}");
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
}

#[test]
fn later_failure_replaces_all_picks_in_proof_and_plan() {
    for plan in [false, true] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        repo.ting_fails = Some((Reach("b/src.py"), Other("bad reach".into())));
        let (report, result) = repo.prove("zut", None, plan, false);
        result.unwrap();
        assert_eq!(report.exit, 0, "{}", report.text());
        let token = "full set, Ting not used: bad reach";
        assert!(report.size.as_ref().unwrap().contains(token));
        assert!(report.text().lines().last().unwrap().contains(token));
        if plan {
            assert!(report.ran.is_empty());
            assert_eq!(report.planned, ["zone:a zut: every test (full set, Ting not used: bad reach)",
                "zone:b zut: every test (full set, Ting not used: bad reach)"]);
        } else {
            assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three", "py:b/test_b.py::test_b"]);
        }
    }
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
    repo.ting_fails = Some((Passage, Other("unknown route".into())));
    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    assert_eq!(report.wide.as_deref(), Some("unknown route"));
    assert!(ran(&report).contains(&"py:a/test_three.py::test_three".into()));
    let top = report.ran.iter().find(|test| test.case.id == "py:top/test_all.py::test_all").unwrap();
    let zones: Vec<_> = top.rows.iter().filter(|r| r.kind == cjin_rows::NODE).map(|r| r.name.as_str()).collect();
    assert_eq!(zones, ["zone:a", "zone:b"]);
    assert!(!report.text().contains("through its interface"));
}
