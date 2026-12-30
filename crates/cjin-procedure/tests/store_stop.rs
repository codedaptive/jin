// codechi:test zit
mod stand_ins;

use cjin_runner::{RunFault, StopKind};
use cjin_store::{Observations, Receipts};
use stand_ins::{failed, id, Repo};
use std::collections::BTreeSet;

#[test]
fn bound_after_launch_names_the_roots_not_listed() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "a/other".into()];
    repo.edit("a/src.py", "2");
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a/other", "cached",
        &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")], &[], &[], None, &[]).unwrap();
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.errors.insert(id("a/test_three.py"), RunFault::Stopped(StopKind::Bound,
        cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1))).into());
    let (mut report, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"], "{}", report.text());
    assert_eq!(report.stop_line.as_deref(), Some("the bound passed; tests left: py:a/test_three.py::test_three (1); roots not listed: py:a/other."));
    report.complete_ending(Some(true));
    assert_eq!(report.stop_line.as_deref(), Some("the bound passed; tests left: py:a/test_three.py::test_three (1); roots not listed: py:a/other. What finished is saved."));
}

fn append_error(report: &mut cjin_report::Report, error: &str) {
    report.add_fault(cjin_cases::ToolFault::from_text(error).unwrap());
    report.findings.extend(cjin_cases::ToolFault::cause(error).unwrap().lines().map(str::to_owned));
}

macro_rules! failed_save_rows {
    ($($name:ident: ($outcome:expr, $expected_exit:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
            repo.outcomes.insert(id("a/test_one.py"), $outcome.into());
            repo.unusable_at = Some(("save_runs", "database unavailable".into()));
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            if $expected_exit == 1 {
                assert!(result.is_ok(), "{result:?}; {}", report.text());
                assert_eq!(report.exit, 1, "{}", report.text());
                assert!(report.findings.iter().any(|line| line == "store not ready, results not kept: database unavailable"), "{}", report.text());
                assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
            } else {
                assert_eq!(failed(result), "4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
            }
            assert_eq!(report.ran.len(), 1, "{}", report.text());
            assert!(repo.store.observations_of(&[id("a/test_one.py")]).unwrap().is_empty());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

failed_save_rows! {
    failed_save_after_pass_stops: ("pass", 4),
    failed_save_after_failure_exits_one: ("fail", 1),
}

macro_rules! second_save_rows {
    ($($name:ident: ($outcome:expr, $expected_exit:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.edit("a/test_zz.py", "1");
            repo.base.insert("a/test_zz.py".into(), "1".into());
            repo.declared.push(("a/test_zz.py".into(), "zut".into()));
            repo.outcomes.insert(id("a/test_zz.py"), "pass".into());
            repo.reaches.get_mut("a/src.py").unwrap().extend(["a/test_three.py".into(), "a/test_zz.py".into()]);
            repo.outcomes.insert(id("a/test_one.py"), $outcome.into());
            repo.jobs = 1;
            repo.reads_window.calls_before_failure.store(1, std::sync::atomic::Ordering::SeqCst);
            repo.unusable_at = Some(("save_runs", "database unavailable".into()));
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            if $expected_exit == 1 {
                assert!(result.is_ok(), "{result:?}; {}", report.text());
                assert_eq!(report.exit, 1, "{}", report.text());
                assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
                assert!(report.findings.iter().any(|line| line == "store not ready, results not kept: database unavailable"), "{}", report.text());
            } else {
                assert_eq!(failed(result), "4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
            }
            assert_eq!(report.ran.len(), 2, "{}", report.text());
            assert_eq!(report.ran[0].case.id, id("a/test_one.py"), "{}", report.text());
            assert_eq!(report.ran[0].outcome, $outcome, "{}", report.text());
            assert!(!repo.store.observations_of(&[id("a/test_one.py")]).unwrap().is_empty());
            assert!(repo.store.observations_of(&[id("a/test_three.py")]).unwrap().is_empty());
            assert!(report.remaining > 0, "{}", report.text());
            assert!(report.pending.iter().any(|(case, _)| case.id == id("a/test_zz.py")), "{}", report.text());
            assert!(!report.ran.iter().any(|run| run.case.id == id("a/test_zz.py")), "{}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

second_save_rows! {
    second_save_after_pass_stops: ("pass", 4),
    second_save_after_failure_exits_one: ("fail", 1),
}

#[test]
fn bound_after_launch_failed_save_is_not_kept() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    let stop_line = cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1));
    repo.errors.insert(id("a/test_three.py"), RunFault::Stopped(StopKind::Bound, stop_line.clone()).into());
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (mut report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "save was not attempted: {}", report.text());
    let error = failed(result);
    assert!(report.findings.iter().any(|line| line == &stop_line), "{}", report.text());
    assert_eq!(error, "4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Bound]));
    assert!(report.stop_line.is_none(), "{}", report.text());
    assert_eq!(report.stop_kept, Some(false));
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
    assert!(report.pending.iter().any(|(case, _)| case.id == id("a/test_three.py")), "{}", report.text());
    let lines: Vec<_> = report.shown_findings().filter(|line| line.starts_with("the bound passed")).collect();
    assert_eq!(lines.len(), 1, "{}", report.text());
    let call_line = lines[0].as_str().to_owned();
    assert!(call_line.contains("tests left: py:a/test_three.py::test_three (1)"), "{call_line}");
    assert!(!call_line.contains(&stop_line), "{call_line}");
    assert!(!call_line.contains("test runs started"), "{call_line}");
    assert!(call_line.ends_with(" What finished is not kept."), "{call_line}");
    assert_eq!(call_line.matches("What finished is not kept.").count(), 1, "{call_line}");
    append_error(&mut report, &error);
    let text = report.text();
    let call_at = text.find(&call_line).unwrap();
    let save_at = text.find("store not ready, results not kept: database unavailable").unwrap();
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    assert!(call_at < save_at, "{text}");
    assert_eq!(text.lines().last(), Some(fault), "{text}");
    assert_eq!(text.matches("the bound passed").count(), 1, "{text}");
    let json = report.json();
    let call_at = json.find(&call_line).unwrap_or_else(|| panic!("{json}"));
    let save_at = json.find("store not ready, results not kept: database unavailable").unwrap_or_else(|| panic!("{json}"));
    assert!(call_at < save_at, "{json}");
    assert!(json.contains("\"reason\":\"store-not-ready\""), "{json}");
}

#[test]
fn told_after_launch_failed_save_is_not_kept() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    repo.errors.insert(id("a/test_three.py"), RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("test_three")).into());
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "save was not attempted: {}", report.text());
    let error = failed(result);
    assert!(report.findings.iter().any(|line| line == "test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."), "{}", report.text());
    assert_eq!(error, "4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Told]));
    assert_eq!(report.stop_kept, Some(false));
    assert!(!report.shown_findings().chain(report.stop_line.iter()).any(|line| line.starts_with("Jin was told to stop; ")), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

macro_rules! saved_stop_rows {
    ($($name:ident: ($error:expr, $kind:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.errors.insert(id("a/test_three.py"), $error);
            let (mut report, result) = repo.prove("zut", Some("a"), false, true);
            assert!(result.is_ok(), "{result:?}; {}", report.text());
            assert_eq!(report.exit, 5, "{}", report.text());
            assert_eq!(report.stop_kind, BTreeSet::from([$kind]), "{}", report.text());
            assert_eq!(report.stop_kept, Some(true), "{}", report.text());
            assert!(report.ran.iter().any(|run| run.case.id == id("a/test_one.py")), "{}", report.text());
            assert!(!repo.store.observations_of(&[id("a/test_one.py")]).unwrap().is_empty());
            if $kind == cjin_report::StopKind::Bound {
                let runner_line = cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1));
                assert!(report.pending.iter().any(|(case, _)| case.id == id("a/test_three.py")), "{}", report.text());
                assert!(report.findings.iter().any(|line| line == &runner_line), "{}", report.text());
                let call_line = report.stop_line.as_deref().unwrap_or("");
                assert!(call_line.starts_with("the bound passed"), "{}", report.text());
                assert!(call_line.contains("tests left: py:a/test_three.py::test_three (1)"), "{call_line}");
                assert!(!call_line.contains(&runner_line), "{call_line}");
                assert!(!call_line.contains("test runs started"), "{call_line}");
                assert!(!call_line.contains("What finished is"), "{call_line}");
                assert_eq!(report.text().matches("the bound passed").count(), 1, "{}", report.text());
                report.complete_ending(Some(true));
                let call_line = report.stop_line.as_deref().unwrap_or("");
                assert!(call_line.ends_with(" What finished is saved."), "{call_line}");
                assert_eq!(call_line.matches("What finished is saved.").count(), 1, "{call_line}");
                assert!(report.findings.iter().any(|line| line == &runner_line), "{}", report.text());
            }
        })+
    };
}

saved_stop_rows! {
    told_after_launch_saved_is_kept: (RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("test_three")).into(), cjin_report::StopKind::Told),
    bound_after_launch_saved_is_kept: (RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1))).into(), cjin_report::StopKind::Bound),
}

macro_rules! failure_before_stop_rows {
    ($($name:ident: $stop:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.outcomes.insert(id("a/test_one.py"), "fail".into());
            let stop: RunFault = $stop;
            repo.errors.insert(id("a/test_three.py"), stop.clone().into());
            let (report, result) = repo.prove("zut", Some("a"), false, true);
            assert!(result.is_ok(), "{result:?}; {}", report.text());
            assert_eq!(report.exit, 1, "{}", report.text());
            assert!(report.stop_kind.contains(&cjin_report::StopKind::Failed), "{}", report.text());
            assert_eq!(report.stop_line.as_deref(), Some("ran fail  0.01s py:a/test_one.py::test_one"), "{}", report.text());
            assert!(report.findings.iter().any(|line| line == stop.message()), "{}", report.text());
            assert_eq!(report.stop_kept, None, "{}", report.text());
        })+
    };
}

failure_before_stop_rows! {
    told_after_failed_test_keeps_the_failure: RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("test_three")),
    bound_after_failed_test_keeps_the_failure: RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1))),
}

#[test]
fn tool_fault_before_failed_save_keeps_the_last_line() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.faulting.push("py:b".into());
    repo.errors.insert(id("a/test_three.py"), RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("test_three")).into());
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (mut report, result) = repo.prove("zut", None, false, true);
    assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:b"), "{}", report.text());
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{}", report.text());
    let error = failed(result);
    let stop = "test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    assert!(report.findings.iter().any(|line| line == stop), "{}", report.text());
    assert_eq!(error, "4:store not ready, results not kept: database unavailable\ntool fault: listing-timeout; slower path: a longer [limits] build");
    append_error(&mut report, &error);
    let text = report.text();
    let stop_at = text.find(stop).unwrap_or_else(|| panic!("{text}"));
    let save_at = text.find("store not ready, results not kept: database unavailable").unwrap_or_else(|| panic!("{text}"));
    let fault = "tool fault: listing-timeout; slower path: a longer [limits] build";
    let fault_at = text.rfind(fault).unwrap_or_else(|| panic!("{text}"));
    assert!(stop_at < save_at && save_at < fault_at, "{text}");
    assert_eq!(text.lines().last(), Some(fault), "{text}");
}

#[test]
fn call_line_leads_exit_4_after_a_failed_save() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    let stopped = cjin_runner::stopped_at_bound("Ting", std::time::Duration::from_secs(1));
    repo.errors.insert(id("a/test_three.py"), RunFault::Stopped(StopKind::Bound, format!("ting:{stopped}")).into());
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (mut report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "{}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
    let error = failed(result);
    assert_eq!(error, "4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Bound]), "{}", report.text());
    assert!(report.stop_line.is_none(), "{}", report.text());
    let call_line = report.shown_findings().find(|line| line.starts_with("the bound passed") && line.ends_with(" What finished is not kept."))
        .unwrap_or_else(|| panic!("{}", report.text())).clone();
    append_error(&mut report, &error);
    let text = report.text();
    let call_at = text.find(&call_line).unwrap_or_else(|| panic!("{text}"));
    let save_at = text.find("store not ready, results not kept: database unavailable").unwrap_or_else(|| panic!("{text}"));
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let fault_at = text.rfind(fault).unwrap_or_else(|| panic!("{text}"));
    assert!(call_at < save_at && save_at < fault_at, "{text}");
    assert_eq!(text.lines().last(), Some(fault), "{text}");
    assert_eq!(text.matches(fault).count(), 1, "{text}");
}

#[test]
fn store_not_ready_before_launch_is_named_with_an_earlier_listing_stop() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.edit("a/src.py", "2");
    repo.seen_failing.push("py:a".into());
    repo.save_fails = Some("disk I/O error".into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"], "{}", report.text());
    assert!(repo.started_cases.lock().unwrap().is_empty(), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.stop_kept, None, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{}", report.text());
    let stop = "a does not compile";
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{}", report.text());
    let text = report.text();
    let fault_at = text.find("store not ready, nothing run: disk I/O error").unwrap_or_else(|| panic!("{text}"));
    let stop_at = text.rfind(stop).unwrap_or_else(|| panic!("{text}"));
    assert!(fault_at < stop_at, "{text}");
    assert_eq!(text.lines().last(), Some(stop), "{text}");
    let error = failed(result);
    assert!(error.starts_with("1:"), "{error}; {}", report.text());
    assert_eq!(error.trim_start_matches("1:").lines().last(), Some("a does not compile"), "{error}");
}

macro_rules! saved_before_late_store_failure_rows {
    ($($name:ident: $runs:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            if !$runs {
                repo.reaches.insert("a/src.py".into(), vec!["a/test_two.py".into()]);
            }
            repo.unusable_at = Some(("receipt", "database unavailable".into()));
            let (report, proved, result) = repo.prove_carried("zit", Some("a"), false, false);
            let text = report.text();
            assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "{result:?}; {text}");
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("zut receipt was not saved");
            assert!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_none(), "{text}");
            assert_eq!(failed(result), "4:store not ready, nothing run: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{text}");
            assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
            assert_eq!(report.ran.len(), usize::from($runs), "{text}");
            assert_eq!(proved.launched, usize::from($runs), "{text}");
            assert_eq!(repo.started_cases.lock().unwrap().len(), usize::from($runs), "{text}");
            if $runs {
                let run = &report.ran[0];
                assert_eq!(run.case.id, id("a/test_one.py"), "{text}");
                assert!(!run.result_id.is_empty(), "{text}");
                assert!(receipt.tests.iter().any(|test| test.test == run.case.id && test.result == run.result_id), "{text}");
                assert!(repo.store.observation_of(&run.result_id).unwrap().is_some(), "{text}");
            } else {
                assert!(receipt.tests.is_empty(), "{text}");
            }
            assert_eq!(report.receipt_written, None, "{text}");
        })+
    };
}

saved_before_late_store_failure_rows! {
    receipt_saved_before_late_store_failure_is_not_lost: false,
    runs_saved_before_late_store_failure_are_not_lost: true,
}

#[test]
fn failed_receipt_save_blocks_the_level_above() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("save_receipt_with_config", "database unavailable".into()));
    let (report, result) = repo.prove("zit", Some("a"), false, false);
    assert_eq!(failed(result), "4:store not ready, results not kept: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
    assert_eq!(report.not_run, ["zone:a zit: not run; zut has no receipt in zone:a: store not ready, results not kept: database unavailable."], "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn failure_before_bound_keeps_the_failed_save_fault() {
    let mut repo = Repo::new();
    repo.jobs = 2;
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    let stop = cjin_runner::stopped_at_bound("test_three", std::time::Duration::from_secs(1));
    repo.errors.insert(id("a/test_three.py"), RunFault::Stopped(StopKind::Bound, stop.clone()).into());
    repo.unusable_at = Some(("save_runs", "database unavailable".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains(&stop)), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"));
    assert!(report.findings.iter().any(|line| line == "store not ready, results not kept: database unavailable"));
}

macro_rules! before_any_launch_stop_rows {
    ($($name:ident: ($error:expr, $exit:expr, $bound:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.git_fails.insert("left_out_files", $error);
            let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
            assert!(result.is_ok(), "{result:?}; {}", report.text());
            assert_eq!(proved.launched, 0, "{}", report.text());
            assert!(repo.started_cases.lock().unwrap().is_empty(), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
            assert_eq!(report.exit, $exit, "{}", report.text());
            assert_eq!(report.stop_kept, None, "{}", report.text());
            let text = report.text();
            let line = if $bound {
                assert!(report.refusal.is_none(), "{text}");
                report.shown_findings().find(|line| line.starts_with("the bound passed")).map(String::as_str).unwrap_or("")
            } else {
                assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Told]), "{text}");
                report.stop_line.as_deref().unwrap_or("")
            };
            assert!(!line.ends_with("What finished is not kept."), "{text}");
            assert!(!line.contains("is saved"), "{text}");
            if $bound {
                assert!(line.contains("the bound passed"), "{text}");
                assert!(!line.contains("test runs started"), "{text}");
                assert!(text.contains("0 test runs started"), "{text}");
                assert_eq!(text.matches("tool fault: no-progress").count(), 1, "{text}");
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{text}");
                let bound_at = text.find(line).unwrap();
                let fault_at = text.find("tool fault:").unwrap();
                assert!(bound_at < fault_at, "{text}");
                assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{text}");
            } else {
                assert!(line.contains("Jin was told to stop"), "{text}");
                assert!(report.faults.is_empty(), "{text}");
            }
        })+
    };
}

before_any_launch_stop_rows! {
    told_before_any_launch_is_neither_kept_nor_not_kept: (RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("git ls-files")), 5, false),
    bound_before_any_launch_is_neither_kept_nor_not_kept: (RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text("git ls-files", std::time::Duration::ZERO, true, "")), 4, true),
}

macro_rules! store_not_ready_after_early_stop_rows {
    ($($name:ident: ($error:expr, $bound:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.git_fails.insert("left_out_files", $error);
            repo.unusable = Some("database unavailable".into());
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            let text = report.text();
            assert!(repo.started_cases.lock().unwrap().is_empty(), "{result:?}; {text}");
            assert!(report.ran.is_empty(), "{result:?}; {text}");
            assert_eq!(report.stop_kept, None, "{result:?}; {text}");
            assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{result:?}; {text}");
            assert_eq!(result, Err(RunFault::Failed("4:store not ready, nothing run: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())), "{text}");
            assert!(!text.contains("store not ready, results not kept"), "{result:?}; {text}");
            assert_eq!(report.exit, 4, "{result:?}; {text}");
            if $bound {
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{result:?}; {text}");
                assert!(text.contains("the bound passed"), "{result:?}; {text}");
                assert_eq!(text.lines().last(), Some("tool fault: no-progress; slower path: a longer --within, or none"), "{result:?}; {text}");
            } else {
                assert!(text.contains("Jin was told to stop"), "{result:?}; {text}");
            }
        })+
    };
}

store_not_ready_after_early_stop_rows! {
    store_not_ready_named_after_a_told_stop_before_launch: (RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("git ls-files")), false),
    store_not_ready_named_after_no_progress: (RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text("git ls-files", std::time::Duration::ZERO, true, "")), true),
}

#[test]
fn full_because_runs_nothing_with_an_unusable_store() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable = Some("database unavailable".into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(failed(result), "4:store not ready, nothing run: database unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}
