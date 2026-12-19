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
        if !ended || !report.ran.is_empty() || report.wide.is_some() {
            failures.push(format!("{expected:?}: {result:?} {}", report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn placement_stop_keeps_the_walk_report() {
    let stop = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
    let mut failures = Vec::new();
    for (file, fault, error, exit, finding, stopped) in [
        ("a/src.py", true, Other(stop.into()), 4, Some("py:b: b listing was stopped at the 360 s deadline, with every process it started."), true),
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
        let kept = report.refusal.is_none() && finding.is_none_or(|line| report.findings.iter().any(|f| f == line));
        if result.is_err() || report.exit != exit || report.wide.is_some() || !kept
            || report.findings.iter().any(|line| line == stop) != stopped {
            failures.push(format!("{file} fault={fault}: expected exit {exit}, got {}; wide {:?}; {result:?} {}", report.exit, report.wide, report.text()));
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
fn contract_wide_restart_keeps_no_runner_and_drops_ting_finding() {
    let mut repo = Repo::new();
    repo.roots.retain(|root| root != "b");
    repo.roots.push("b/test_b.py".into());
    repo.edit("b/lib.rs", "2");
    repo.edit("a/src.py", "2");
    repo.placement_error = Some(TooOld("0.9".into()));
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(report.wide.is_some(), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("public interface")), "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "no-runner"), "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("b/lib.rs") && line.contains("no runner lists tests for it")), "{}", report.text());
}

#[test]
fn restart_bound_keeps_the_first_listing_fault() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.faulting_once.push("py:b".into());
    repo.placement_error = Some(Other("ccting reach was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into()));
    let (report, result) = repo.prove("zut", None, false, false);
    assert!(result.unwrap_err().starts_with("4:the bound passed before the first test could be launched"));
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{}", report.text());
}

#[test]
fn contract_wide_restart_keeps_a_first_listing_fault() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.faulting_once.push("py:b".into());
    repo.placement_error = Some(TooOld("0.9".into()));
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(report.wide.is_some(), "{}", report.text());
    assert_eq!(repo.listed.lock().unwrap().iter().filter(|source| *source == "py:b").count(), 2);
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
}

#[test]
fn contract_plan_names_a_missing_listing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    assert!(report.wide.is_none(), "{}", report.text());
    assert!(!report.planned.iter().any(|line| line.contains("would go wide")), "{}", report.text());
    assert!(report.planned.iter().any(|line| line == "py:a: its tests are not yet known: no listing of it is kept. prove lists it first, then decides whether the run goes wide."), "{}", report.text());
}

#[test]
fn contract_plan_omits_a_kept_listing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    let (report, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    assert!(!report.planned.iter().any(|line| line.contains("no listing of it is kept")), "{}", report.text());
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

fn restart_repo() -> Repo {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.faulting_once.push("py:b".into());
    repo.placement_error = Some(TooOld("0.9".into()));
    repo
}

#[test]
fn restart_open_keeps_the_first_listing_fault() {
    let mut repo = restart_repo();
    repo.git_fails.insert("file_states", "wide read failed".into());
    repo.fail_on_call.insert("file_states", 2);
    let (report, result) = repo.prove("zut", None, false, false);
    assert_eq!(result.unwrap_err(), "4:wide read failed");
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"));
}

#[test]
fn blobs_fail_on_the_requested_call_only() {
    let mut repo = Repo::new();
    repo.git_fails.insert("blobs", "second read".into());
    repo.fail_on_call.insert("blobs", 2);
    repo.with_world(|world| {
        let ids = [repo.states["a/test_one.py"].clone(), repo.states["a/test_two.py"].clone()];
        let read = || world.repo.blobs(world.top, &ids);
        assert_eq!(read().unwrap().len(), 2);
        assert_eq!(read().unwrap_err(), "second read");
        assert_eq!(read().unwrap().len(), 2);
    });
}

struct Retry<'a> {
    runners: &'a dyn cjin_procedure::Runners,
    wide: Option<&'a dyn cjin_procedure::Runners>,
}

impl cjin_procedure::Runners for Retry<'_> {
    fn runner(&self, kind: &str) -> &dyn cjin_runner::Runner {
        self.runners.runner(kind)
    }

    fn wide(&self) -> Option<&dyn cjin_procedure::Runners> {
        self.wide
    }

    fn prepare(&self, cases: &[(cjin_cases::TestCase, Vec<String>)], jobs: usize) -> Result<std::collections::BTreeSet<String>, String> {
        if self.wide.is_none() {
            return Err(cjin_runner::told_to_stop("wide preparation"));
        }
        self.runners.prepare(cases, jobs)
    }
}

fn retry_with(repo: &Repo, wide: &Repo, stop: bool) -> cjin_report::Report {
    repo.with_world(|picked| wide.with_world(|retry| {
        let stopping = Retry { runners: retry.runners, wide: None };
        let runners = Retry { runners: picked.runners, wide: Some(if stop { &stopping } else { retry.runners }) };
        let world = cjin_procedure::World { runners: &runners, ..*picked };
        let ask = cjin_procedure::Ask {
            level: if stop { "zit" } else { "zut" }.into(), base: "HEAD".into(), jobs: 1, ..Default::default()
        };
        let mut report = cjin_report::Report::default();
        let proved = cjin_procedure::prove(&world, &ask, &mut report).unwrap();
        assert_eq!(proved.stopped, usize::from(stop));
        report
    }))
}

#[test]
fn restart_stop_keeps_the_first_listing_fault_and_not_run() {
    let mut wide = Repo::new();
    wide.failing.push("py:a".into());
    let report = retry_with(&restart_repo(), &wide, true);
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"));
    assert!(report.findings.contains(&cjin_runner::told_to_stop("wide preparation")));
    assert_eq!(report.not_run.len(), 1, "{}", report.text());
    assert!(report.not_run[0].starts_with("zone:a zit:"));
}

#[test]
fn restart_lists_with_ting_free_runners_before_any_picked_launch() {
    let picked = restart_repo();
    let wide = Repo::new();
    let report = retry_with(&picked, &wide, false);
    assert_eq!(picked.peak.load(Relaxed), 0);
    assert!(picked.listed.lock().unwrap().contains(&"py:b".into()));
    assert!(wide.listed.lock().unwrap().contains(&"py:b".into()));
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three", "py:b/test_b.py::test_b"]);
    assert_eq!(wide.finish_count.load(Relaxed), 1);
}

fn drops_picked_findings(repo: &Repo, level: &str, token: &str) {
    let (picked, result) = repo.prove(level, None, false, false);
    result.unwrap();
    assert!(picked.findings.iter().any(|line| line.contains(token)), "{:?}", picked.findings);
    let mut report = cjin_report::Report { findings: picked.findings, ..Default::default() };
    let mut retry = Repo::new();
    retry.placement_error = Some(TooOld("0.9".into()));
    retry.edit("b/src.py", "2");
    retry.with_world(|world| {
        let ask = cjin_procedure::Ask { level: "zut".into(), base: "HEAD".into(), jobs: 1, ..Default::default() };
        cjin_procedure::prove(world, &ask, &mut report).unwrap();
    });
    assert!(report.wide.is_some());
    assert!(!report.findings.iter().any(|line| line.contains(token)), "{:?}", report.findings);
}

#[test]
fn restart_drops_passage() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.passages.insert(("top/test_all.py".into(), vec!["a".into()]), cjin_ting::Passage::Around);
    drops_picked_findings(&repo, "rit", "top/test_all.py");
}

#[test]
fn restart_drops_placement() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.inline.insert(stand_ins::id("a/test_one.py"), "a/".into());
    drops_picked_findings(&repo, "zut", "py:a/test_one.py::test_one");
}

#[test]
fn restart_drops_product_code() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let test = "rs:a/unit/lib::tests::inside";
    repo.inline.insert(test.into(), "a/src.py".into());
    repo.outcomes.insert(test.into(), "pass".into());
    drops_picked_findings(&repo, "zut", "a/src.py");
}

#[test]
fn restart_drops_uncertain_edge() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.uncertain.push("a/test_three.py".into());
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.reads.insert(stand_ins::id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.edit("a/src.py", "2");
    repo.prove("zut", None, false, false).1.unwrap();
    repo.edit("a/src.py", "3");
    drops_picked_findings(&repo, "zut", "a/test_three.py");
}
