// codechi:test zit
mod stand_ins;
use cjin_ting::{NotReady, TingError::*};
use stand_ins::{in_order, ran, Question::*, Repo};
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
fn proven_reports_left_out_read_failure_as_git_fault() {
    let mut repo = Repo::new();
    repo.git_fails.insert("left_out_files", cjin_runner::RunFault::Failed("boom".into()));
    let (_, result) = repo.proven("zut", Some("a"));
    let error = stand_ins::failed(result);
    assert!(error.starts_with("4:"), "{error}");
    assert!(error.contains("boom"), "{error}");
    assert!(error.contains("tool fault: git"), "{error}");
    assert!(!error.contains("tool fault: internal"), "{error}");
}

#[test]
fn proven_does_not_add_zone_claims_to_a_root_failure() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("rit", None, false, false).1.unwrap();
    let test = "py:top/test_all.py::test_other";
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test, key: "other", rows: &[], duration_ms: Some(1), platform: "",
        outcome: "fail", output: "failure", caller: "", group: None, reason: None,
    }], &[]).unwrap();
    repo.ting_forbidden = true;
    let (report, result) = repo.proven("rit", None);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains(test) && line.contains("stored fail for the code now")), "{}", report.text());
}

#[test]
fn stops_do_not_start_a_wide_proof() {
    let signal = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";
    let mut failures = Vec::new();
    for (question, error, expected) in [
        (Fresh, stand_ins::ting_cut(), 4),
        (Fresh, NotReady(NotReady::Stopped(cjin_ting::StopKind::Told, signal.into(), None)), 5),
        (Reach("a/src.py"), Stopped(cjin_ting::StopKind::Told, "ccting reach was ended because Jin was told to stop, ...".into()), 5),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.ting_fails = Some((question, error));
        let (report, proved, result) = repo.prove_carried("zut", None, false, false);
        let ended = result.is_ok() && report.exit == expected && proved.launched == 0;
        let bound_fault = report.faults.iter().any(|fault| fault.reason == "no-progress");
        let waited = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
        let bound_findings = report.shown_refusal().is_none()
            && report.shown_findings().collect::<Vec<_>>().windows(2).any(|lines| lines[0] == &waited && *lines[1] == "the bound passed before the first test could be launched; how many tests are left is not yet known.")
            && report.shown_findings().any(|finding| finding == "0 test runs started, and neither a finished test nor the whole listing of a root was saved.")
            && in_order(&report.text(), &[&waited, "finding: the bound passed", "0 test runs started, and neither", "tool fault: no-progress"])
            && report.text().matches(&waited).count() == 1;
        if !ended || !report.ran.is_empty() || report.wide.is_some()
            || (expected == 4 && (!bound_fault || !bound_findings)) {
            failures.push(format!("{expected:?}: {result:?} {}", report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn change_bound_after_git_names_only_changed_zone_roots() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Reach("a/src.py"), stand_ins::ting_cut()));
    let (report, proved, result) = repo.prove_carried("zut", None, false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    assert!(repo.git_reads.lock().unwrap().contains(&"file_states_at"));
    assert!(repo.listed.lock().unwrap().is_empty());
    assert_eq!(proved.launched, 0);
    let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
    assert!(report.shown_refusal().is_none(), "{}", report.text());
    assert!(report.shown_findings().collect::<Vec<_>>().windows(2).any(|lines| lines[0] == &wait && *lines[1] == "the bound passed before the first test could be launched; roots not listed: py:a, rs:a."), "{}", report.text());
    assert!(in_order(&report.text(), &[&wait, "finding: the bound passed", "0 test runs started, and neither", "tool fault: no-progress"]), "{}", report.text());
    assert_eq!(report.text().matches(&wait).count(), 1, "{}", report.text());
}

#[test]
fn placement_stop_keeps_the_walk_report() {
    let stop = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
    let mut failures = Vec::new();
    for (name, fault, exit) in [("listing fault before signal", true, 4), ("no fault", false, 5)] {
        if !stand_ins::told_row_in_child("placement_stop_keeps_the_walk_report", name) { continue; }
        let mut repo = Repo::new();
        repo.stop_at_placement_told = true;
        repo.edit("a/src.py", "2");
        if fault {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
        }
        repo.placement_error = Some(Stopped(cjin_ting::StopKind::Told, stop.into()));
        let (report, proved, result) = repo.prove_carried("zut", None, false, false);
        let text = report.text();
        let json = report.json();
        let told = "Jin was told to stop; it ended 1 run and launched nothing more.";
        let ending = if fault {
            report.faults.iter().any(|item| item.reason == "listing-timeout")
                && report.refusal.as_deref().is_some_and(|line| line.contains("py:b: b listing"))
                && text.find(told).zip(text.rfind("\ntool fault: listing-timeout")).is_some_and(|(told, fault)| told < fault)
                && text.lines().last().is_some_and(|line| line.starts_with("tool fault: listing-timeout"))
        } else {
            report.refusal.is_none() && text.lines().last().is_some_and(|line| {
                line.starts_with(told) && json.contains(&format!("\"work_stopped\":\"{line}\""))
            })
        };
        if result.is_err() || proved.launched != 0 || report.exit != exit || report.wide.is_some()
            || !json.contains("\"stop_line\":null") || !report.findings.iter().any(|line| line == stop)
            || text.matches("Jin was told to stop; ").count() != 1 || !text.contains(told) || !ending {
            failures.push(format!("{name}: expected exit {exit}; {result:?}; {text}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn placement_bound_keeps_the_attempt_fault() {
    let mut failures = Vec::new();
    for fault in [true, false] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        if fault {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
        }
        let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")];
        let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
        cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "cached", &rows, &tests, &[], None, &test_files).unwrap();
        cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "cached", &rows, &[], &[], None, &[]).unwrap();
        repo.placement_error = Some(stand_ins::ting_cut());
        let (report, proved, result) = repo.prove_carried("zut", None, false, false);
        let kept = report.faults.iter().any(|item| item.reason == "listing-timeout");
        let no_progress = report.faults.iter().any(|item| item.reason == "no-progress");
        let ended = result.is_ok() && proved.launched == 0 && proved.listings_saved == 0;
        let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
        let bound_findings = report.shown_findings().collect::<Vec<_>>().windows(2).any(|lines| {
            lines[0] == &wait && *lines[1] == "the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_one (1)."
        }) && in_order(&report.text(), &[&wait, "finding: the bound passed", "0 test runs started, and neither", "tool fault: no-progress"])
            && report.text().matches(&wait).count() == 1
            && report.shown_findings().any(|finding| finding == "0 test runs started, and neither a finished test nor the whole listing of a root was saved.")
            && !report.shown_refusal().as_deref().unwrap_or("").lines().any(|line| line == wait || line.starts_with("the bound passed"))
            && (fault || report.shown_refusal().is_none());
        if !ended || report.exit != 4 || report.wide.is_some() || !report.ran.is_empty()
            || kept != fault || !no_progress || report.faults.len() != if fault { 2 } else { 1 } || !bound_findings
            || report.text().matches("0 test runs started").count() != 1
            || report.text().lines().filter(|line| line.starts_with("finding: the bound passed")).count() != 1
            || (fault && !report.text().lines().last().is_some_and(|line| line.starts_with("tool fault: listing-timeout; slower path:"))) {
            failures.push(format!("fault={fault}: expected exit 4, got {}; {result:?}; faults {:?}; refusal {:?}; {}", report.exit, report.faults, report.shown_refusal(), report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

macro_rules! placement_cut_case {
    ($name:ident, $error:expr, $check:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")];
            let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
            cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "cached", &rows, &tests, &[], None, &test_files).unwrap();
            cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "cached", &rows, &[], &[], None, &[]).unwrap();
            repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
            repo.placement_errors.insert("cargo".into(), $error);
            let (report, proved, result) = repo.prove_carried("zut", None, false, false);
            assert!(result.is_ok(), "{result:?} {}", report.text());
            assert_eq!(proved.launched, 0, "{}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
            assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
            assert!(!report.faults.iter().any(|fault| fault.reason == "internal"), "{}", report.text());
            assert!(report.shown_refusal().is_none(), "{}", report.text());
            assert!(report.shown_findings().any(|line| line.contains("tests left: py:a/test_one.py::test_one")), "{}", report.text());
            ($check)(&report);
        }
    };
}

placement_cut_case!(bound_then_ting_not_ready_names_both, NotReady(NotReady::NoIndex), |report: &cjin_report::Report| {
    assert!(report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
    assert!(report.shown_findings().any(|line| line == "Ting not ready, nothing run: Ting has no index of this folder: run ccting init"), "{}", report.text());
});

placement_cut_case!(bound_then_git_fault_names_cause_first, Other("gone\ntool fault: git; slower path: retry".into()), |report: &cjin_report::Report| {
    let text = report.text();
    assert!(report.faults.iter().any(|fault| fault.reason == "git"), "{text}");
    assert!(text.find("gone").zip(text.find("tool fault:")).is_some_and(|(cause, fault)| cause < fault), "{text}");
});

placement_cut_case!(bound_then_told_keeps_the_bound_first, Stopped(cjin_ting::StopKind::Told, "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.".into()), |report: &cjin_report::Report| {
    let text = report.text();
    assert!(in_order(&text, &["finding: the --within bound passed while Jin waited for Ting to be ready for ",
        "finding: the bound passed", "because Jin was told to stop", "tool fault: no-progress"]), "{text}");
    assert!(report.stop_line.is_none(), "{text}");
});

#[test]
fn placement_bound_after_listing_refusal_with_no_work_left_names_no_progress_once() {
    let mut repo = Repo::new();
    let test = "py:a/test_one.py::test_one";
    repo.roots = ["a", "b"].map(String::from).to_vec();
    repo.cargo_roots.clear();
    repo.outcomes.retain(|id, _| id == test);
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")];
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "cached", &rows,
        &[test.into()], &[], None, &[(test.into(), "a/test_one.py".into())]).unwrap();
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test, key: "stored", rows: &rows, duration_ms: Some(1), platform: "test",
        outcome: "pass", output: "", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.faulting.push("py:b".into());
    repo.placement_error = Some(stand_ins::ting_cut());
    let (report, proved, result) = repo.prove_carried("zut", None, false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(proved.listings_saved, 0, "{text}");
    assert_eq!(proved.launched, 0, "{text}");
    assert!(report.pending.is_empty(), "{text}");
    assert!(report.answered.iter().any(|(case, _)| case.id == test), "{text}");
    assert!(repo.listed.lock().unwrap().iter().any(|root| root == "py:b"), "{text}");
    assert!(report.refusal.is_some(), "{text}");
    assert_eq!(report.exit, 4, "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert!(report.findings.iter().any(|line| line == "0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{text}");
    assert_eq!(text.matches("0 test runs started").count(), 1, "{text}");
    assert_eq!(text.lines().filter(|line| line.starts_with("finding: the bound passed")).count(), 1, "{text}");
    assert!(text.lines().last().is_some_and(|line| line.starts_with("tool fault: listing-timeout")), "{text}");
}

#[test]
fn placement_bound_with_no_work_left_then_told_names_the_stop() {
    if !stand_ins::told_row_in_child("placement_bound_with_no_work_left_then_told_names_the_stop", "only") { return; }
    let mut repo = Repo::new();
    repo.stop_at_placement_told = true;
    let placed = "py:a/test_one.py::test_one";
    let widened = "py:a/test_three.py::test_three";
    let raw_told = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
    repo.cargo_roots.clear();
    repo.outcomes.retain(|test, _| test == placed || test == widened);
    repo.inline.insert(widened.into(), "a/".into());
    repo.edit("a/src.py", "2");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")];
    for test in [placed, widened] {
        cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
            test, key: "stored", rows: &rows, duration_ms: Some(1), platform: "test",
            outcome: "pass", output: "", caller: "prove", reason: None, group: None,
        }, &[]).unwrap();
    }
    repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
    repo.placement_errors.insert("cargo".into(), Stopped(cjin_ting::StopKind::Told, raw_told.into()));
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(proved.listings_saved, 1, "{text}");
    assert_eq!(proved.launched, 0, "{text}");
    assert!(report.pending.is_empty(), "{text}");
    assert!(!text.lines().any(|line| line.starts_with("the bound passed") || line.starts_with("finding: the bound passed")), "{text}");
    assert_eq!(text.matches("Jin was told to stop; ").count(), 1, "{text}");
    assert!(text.contains("Jin was told to stop; it ended 1 run and launched nothing more."), "{text}");
    assert!(report.findings.iter().any(|line| line == raw_told), "{text}");
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
    assert!(report.refusal.is_none(), "{text}");
    let json = report.json();
    assert!(json.contains("\"stop_line\":null"), "{json}");
    assert!(text.lines().last().is_some_and(|line| {
        line.starts_with("Jin was told to stop; it ended 1 run and launched nothing more.")
            && json.contains(&format!("\"work_stopped\":\"{line}\""))
    }), "{text}\n{json}");
    assert_eq!(report.exit, 5, "{text}");
}

macro_rules! placement_bound_cached_then_told {
    ($($name:ident: $outcome:expr, $fault:expr, $exit:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if !stand_ins::told_row_in_child(stringify!($name), "only") { return; }
            let mut repo = Repo::new();
            repo.stop_at_placement_told = true;
            let placed = "py:a/test_one.py::test_one";
            let raw_told = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
            repo.edit("a/src.py", "2");
            if $fault {
                repo.edit("b/src.py", "2");
                repo.faulting.push("py:b".into());
            }
            let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")];
            let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
            cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "cached", &rows, &tests, &[], None, &test_files).unwrap();
            cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "cached", &rows, &[], &[], None, &[]).unwrap();
            cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
                test: placed, key: "stored", rows: &rows, duration_ms: Some(1), platform: "test",
                outcome: $outcome, output: "", caller: "prove", reason: None, group: None,
            }, &[]).unwrap();
            repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
            repo.placement_errors.insert("cargo".into(), Stopped(cjin_ting::StopKind::Told, raw_told.into()));
            let (report, proved, result) = repo.prove_carried("zut", None, false, false);
            let text = report.text();
            let json = report.json();
            let told = "Jin was told to stop; it ended 1 run and launched nothing more.";
            assert!(result.is_ok(), "{result:?}: {text}");
            assert_eq!(proved.listings_saved, 0, "{text}");
            assert_eq!(proved.launched, 0, "{text}");
            assert!(report.answered.iter().any(|(case, answer)| case.id == placed && answer.outcome == $outcome), "{text}");
            assert!(report.pending.is_empty(), "{text}");
            assert!(!text.lines().any(|line| line.starts_with("the bound passed") || line.starts_with("finding: the bound passed")), "{text}");
            assert_eq!(report.exit, $exit, "{text}");
            assert_eq!(text.matches("Jin was told to stop; ").count(), 1, "{text}");
            assert!(text.contains(told), "{text}");
            if $fault {
                assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{text}");
                assert!(text.find(told).zip(text.rfind("\ntool fault: listing-timeout")).is_some_and(|(told, fault)| told < fault), "{text}");
                assert!(text.lines().last().is_some_and(|line| line.starts_with("tool fault: listing-timeout")), "{text}");
            } else if $outcome == "fail" {
                assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
                assert!(report.stop_line.is_some(), "{text}");
                let line = report.stop_line.as_deref().unwrap();
                assert!(line.contains("answered fail") && line.contains(placed), "{text}");
                assert!(text.find(told).zip(text.rfind(line)).is_some_and(|(told, stop)| told < stop), "{text}");
                assert_eq!(text.lines().last(), Some(line), "{text}");
                assert!(json.contains(&format!("\"stop_line\":\"{line}\"")), "{json}");
            } else {
                assert!(report.refusal.is_none(), "{text}");
                assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
                assert!(report.stop_line.is_some(), "{text}");
                let line = report.stop_line.as_deref().unwrap();
                assert!(line.starts_with(told), "{text}");
                assert_eq!(text.lines().last(), Some(line), "{text}");
                assert!(json.contains(&format!("\"work_stopped\":\"{line}\"")), "{json}");
            }
        })+
    };
}

placement_bound_cached_then_told! {
    cached_pass_bound_without_work_then_told: "pass", false, 5,
    cached_failure_bound_without_work_then_told: "fail", false, 1,
    earlier_listing_fault_bound_without_work_then_told: "pass", true, 4,
}

#[test]
fn plan_with_a_bound_cut_exits_0() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.placement_error = Some(stand_ins::ting_cut());
    let (report, proved, result) = repo.prove_carried("zut", None, true, false);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(proved.launched, 0, "{}", report.text());
    assert!(report.stop_line.is_none() && report.stop_kind.is_empty(), "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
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
