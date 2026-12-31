// codechi:test rit
mod stand_ins;
use cjin_ting::{NotReady, NotYetWhy::*, Note, TingError::*};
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
        if ready {
            result.unwrap();
            assert_eq!(report.exit, 0, "{}", report.text());
        } else {
            assert!(result.unwrap_err().contains("ting-not-ready"));
        }
        assert_eq!(repo.ready_calls.load(Relaxed), 1, "plan={plan}, ready={ready}");
        if !ready {
            assert_eq!(repo.later_calls.load(Relaxed), 0, "plan={plan}");
        }
    }
}

#[test]
fn ting_fault_in_proof_and_plan() {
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
            if let Some(reason) = expected {
                assert!(result.unwrap_err().starts_with(&format!("4:Ting not ready, nothing run: {reason}")));
                assert!(repo.runs_seen.lock().unwrap().is_empty());
            } else {
                result.unwrap();
                assert_eq!(report.exit, 0, "{}", report.text());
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
fn stops_do_not_start_a_full_without_ting_proof() {
    let bound = "ccting status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let signal = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";
    let mut failures = Vec::new();
    for (question, error, expected) in [
        (Fresh, NotReady(NotReady::Failed(bound.into())), Err("4:the bound passed before the first test could be launched")),
        (Fresh, NotReady(NotReady::Failed(signal.into())), Ok(5)),
        (Reach("a/src.py"), Other("ccting reach was ended because Jin was told to stop, ...".into()), Ok(5)),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.ting_fails = Some((question, error));
        let (report, result) = repo.prove("zut", None, false, false);
        let ended = match (&result, expected) {
            (Err(message), Err(prefix)) => message.starts_with(prefix),
            (Ok(proved), Ok(exit)) => report.exit == exit && proved.launched == 0,
            _ => false,
        };
        if !ended || !report.ran.is_empty() {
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
        if result.is_err() || report.exit != exit || !kept
            || report.findings.iter().any(|line| line == stop) != stopped {
            failures.push(format!("{file} fault={fault}: expected exit {exit}, got {}; {result:?} {}", report.exit, report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn not_ready_stops_before_launch() {
    let pending = |why| Some((Fresh, NotReady(NotReady::NotYet(why))));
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
        let error = result.unwrap_err();
        assert!(error.starts_with(&format!("4:Ting not ready, nothing run: {expected}")), "{error}");
        assert!(report.ran.is_empty() && repo.runs_seen.lock().unwrap().is_empty());
    }
}

#[test]
fn unreadable_status_at_every_call_stops() {
    let reason = "Ting failed: unrecognised status: {}";
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let error = NotReady(NotReady::Failed("unrecognised status: {}".into()));
    repo.ting_fails = Some((Every, error.clone()));
    repo.placement_error = Some(error);
    let (report, result) = repo.prove("zut", None, false, false);
    assert!(result.unwrap_err().starts_with(&format!("4:Ting not ready, nothing run: {reason}")));
    assert!(report.ran.is_empty());
}

#[test]
fn later_failure_stops_in_proof_and_plan() {
    for plan in [false, true] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        repo.ting_fails = Some((Reach("b/src.py"), Other("bad reach".into())));
        let (report, result) = repo.prove("zut", None, plan, false);
        assert!(result.unwrap_err().starts_with("4:Ting not ready, nothing run: bad reach"));
        assert!(repo.runs_seen.lock().unwrap().is_empty());
        assert!(report.ran.is_empty() && report.planned.is_empty());
    }
}

#[test]
fn full_without_ting_zut_skips_untouched_zone_declarations() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
    assert!(!repo.requested_blobs.lock().unwrap().contains(&repo.states["b/test_b.py"]));
}

#[test]
fn full_without_ting_reports_an_unlisted_level_from_the_file() {
    let mut repo = Repo::new();
    repo.edit("a/test_one.py", "2");
    repo.texts.insert("a/test_one.py".into(), "# codechi:test unit\n".into());
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(report.findings.iter().any(|line| line.contains("a/test_one.py declares level unit, which jin.toml does not list")));
    assert!(ran(&report).contains(&"py:a/test_one.py::test_one".into()));
    assert_eq!(repo.later_calls.load(Relaxed), 0);
}

#[test]
fn full_without_ting_results_hold_on_the_zone_hash() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.ran.len(), 2);
    for test in first.ran {
        assert!(test.rows.iter().any(|row| row.kind == cjin_rows::NODE && row.name == "zone:a"));
    }
    repo.ting_fails = None;
    let (second, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(second.ran.is_empty(), "{}", second.text());
    assert_eq!(second.held + second.answered.len(), 2);
}

#[test]
fn repository_test_covers_even_the_untouched_zone() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Passage, Other("unknown route".into())));
    let (report, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert!(report.size.as_deref().unwrap().contains("full run: asked"));
    assert!(ran(&report).contains(&"py:a/test_three.py::test_three".into()));
    let top = report.ran.iter().find(|test| test.case.id == "py:top/test_all.py::test_all").unwrap();
    let zones: Vec<_> = top.rows.iter().filter(|r| r.kind == cjin_rows::NODE).map(|r| r.name.as_str()).collect();
    assert_eq!(zones, ["zone:a", "zone:b"]);
    assert!(!report.text().contains("through its interface"));
}

#[test]
fn full_without_ting_zit_skips_a_rit_declared_cargo_target() {
    let test = "rs:a/test/suite::works";
    let holder = "a/tests/suite/main.rs";
    let mut failures = Vec::new();
    for zone in [None, Some("a")] {
        let mut repo = Repo::new();
        repo.states.insert(holder.into(), "1".into());
        repo.base.insert(holder.into(), "1".into());
        repo.declared.push((holder.into(), "rit".into()));
        repo.outcomes.insert(test.into(), "pass".into());
        repo.inline.insert(test.into(), "a/tests/suite/".into());
        repo.holders.insert(test.into(), holder.into());
        repo.edit("a/src.py", "2");
        repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
        let (report, result) = repo.prove("zit", zone, false, true);
        let ran = ran(&report);
        if result.is_err() || ran.contains(&test.to_string())
            || !ran.contains(&"py:a/test_two.py::test_two".to_string()) {
            failures.push(format!("zone {zone:?}: ran {ran:?}; {result:?}; {}", report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
