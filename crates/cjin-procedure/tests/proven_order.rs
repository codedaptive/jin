// codechi:test zit
mod stand_ins;
use cjin_repo::FileStates;
use cjin_store::Receipts;
use stand_ins::Repo;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::time::{Duration, Instant};

fn ran_in_child(name: &str) -> bool {
    if std::env::var_os("CJIN_PROVEN_TOLD_CHILD").is_some() {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("CJIN_PROVEN_TOLD_CHILD", "1")
        .output().unwrap();
    assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    true
}

#[test]
fn told_after_a_holding_receipt_leaves_the_next_listing_unnamed() {
    if ran_in_child("told_after_a_holding_receipt_leaves_the_next_listing_unnamed") {
        return;
    }
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    let mut receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    let mut child = receipt.clone();
    child.node = "child:a".into();
    child.code = "child".into();
    child.files.clear();
    child.tests.clear();
    child.children.clear();
    child.outside = [("/external/one".into(), "1".into())].into();
    receipt.children.push(repo.save_receipt_now(&child));
    repo.save_receipt_now(&receipt);
    repo.outside = child.outside;
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:b", Some("b cannot be listed")).unwrap();
    let checked = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("/external/one".into(), checked.clone()));
    let mut report = cjin_report::Report::default();
    let result = repo.with_world(|world| {
        cjin_procedure::proven_on_clock(world, "zut", None, Some("HEAD"), &mut report, Instant::now(), &|| {
            if checked.swap(0, Ordering::SeqCst) != 0 {
                cjin_runner::request_stop();
            }
            Duration::ZERO
        })
    });
    let text = report.text();
    let told = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";
    assert_eq!(result, Ok(()), "{text}");
    assert!(report.receipts.iter().any(|line| line.starts_with("zone:a zut:") && line.contains("holds")), "{text}");
    assert!(!text.contains("the last listing of py:b failed"), "{text}");
    assert_eq!(report.exit, 5, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(told), "{text}");
    assert_eq!(text.lines().last(), Some(told), "{text}");
}

#[test]
fn a_miss_met_first_stands_before_a_later_nodes_listing_stop() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    cjin_store::Inventories::save_failed_inventory(&repo.store, "py:b", "failure",
        &[cjin_rows::Row::new(cjin_rows::WT, "b/src.py", &repo.states["b/src.py"])], "b cannot be listed").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:b", Some("b cannot be listed")).unwrap();
    let (report, result) = repo.proven("zut", None);
    assert_eq!(result, Ok(()));
    let stop = "not proven: zone:a zut has no receipt for its code. prove --level zut proves it.";
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{}", report.text());
    assert!(report.findings.iter().any(|f| f.contains("zone:b: its tests cannot be known: the last listing of py:b failed")), "{}", report.text());
    assert_eq!(report.text().lines().last(), Some(stop));
    assert_eq!(report.exit, 1);
}

#[test]
fn unlistable_node_never_claims_a_receipt_holds_or_an_extra_miss() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Inventories::save_failed_inventory(&repo.store, "py:a", "failure",
        &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", &repo.states["a/src.py"])], "a cannot be listed").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("a cannot be listed")).unwrap();
    let (report, result) = repo.proven("zut", Some("a"));
    assert_eq!(result, Ok(()));
    assert!(!report.receipts.iter().any(|r| r.contains("zone:a") && r.contains("holds")), "{}", report.text());
    assert!(!report.text().contains("not proven: zone:a"), "{}", report.text());
    assert!(report.stop_line.as_deref().is_some_and(|s| s.contains("the last listing of py:a failed")), "{}", report.text());
    assert_eq!(report.exit, 1);
}

#[test]
fn a_listing_stop_met_first_survives_a_later_non_store_error() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.default_zones.push("c".into());
    repo.roots.push("c".into());
    repo.edit("c/src.py", "1");
    let (first, result) = repo.prove("zut", Some("b"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:b/test_b.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    cjin_store::Inventories::save_failed_inventory(&repo.store, "py:a", "failure",
        &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", &repo.states["a/src.py"])], "a cannot be listed").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("a cannot be listed")).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: internal".into()));
    let (report, result) = repo.proven("zut", None);
    assert_eq!(result, Ok(()), "{}", report.text());
    assert_eq!(report.stop_line.as_deref(), Some(
        "zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (a cannot be listed). Fix what stopped it, then prove."
    ), "{}", report.text());
    assert!(report.findings.iter().any(|f| f == "cannot place test"), "{}", report.text());
    assert!(report.faults.iter().any(|f| f.reason == "internal"), "{}", report.text());
    assert!(report.findings.iter().any(|f| f == "not proven: zone:c zut has no receipt for its code. prove --level zut proves it."), "{}", report.text());
    assert_eq!(report.exit, 1);
}

#[test]
fn a_fault_that_does_not_end_the_walk_leaves_a_later_unlistable_node_exit_1() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:a/test_one.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    cjin_store::Inventories::save_failed_inventory(&repo.store, "py:b", "failure",
        &[cjin_rows::Row::new(cjin_rows::WT, "b/src.py", &repo.states["b/src.py"])], "b cannot be listed").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:b", Some("b cannot be listed")).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: internal".into()));
    let (report, result) = repo.proven("zut", None);
    let text = report.text();
    let stop = "zone:b: its tests cannot be known: the last listing of py:b failed for the files it holds now (b cannot be listed). Fix what stopped it, then prove.";
    assert_eq!(result, Ok(()), "{text}");
    assert_eq!(report.exit, 1, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{text}");
    assert!(report.findings.iter().any(|f| f.contains("cannot place test")), "{text}");
    assert!(report.faults.iter().any(|f| f.reason == "internal"), "{text}");
    assert_eq!(text.lines().last(), Some(stop), "{text}");
    assert_eq!(text.matches("cannot place test").count(), 1, "{text}");
}

#[test]
fn a_fault_then_a_later_missing_receipt_exits_1_with_the_fault_named_first() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:a/test_one.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: internal".into()));
    let (report, result) = repo.proven("zut", None);
    let text = report.text();
    let stop = "not proven: zone:b zut has no receipt for its code. prove --level zut proves it.";
    assert_eq!(result, Ok(()), "{text}");
    assert_eq!(report.exit, 1, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{text}");
    assert_eq!(text.lines().last(), Some(stop), "{text}");
    assert_eq!(text.matches("cannot place test").count(), 1, "{text}");
    assert!(text.find("cannot place test") < text.find(stop), "{text}");
    assert_eq!(report.faults.iter().filter(|f| f.reason == "internal").count(), 1, "{text}");
}

#[test]
fn a_fault_with_no_stop_ends_proven_on_that_fault() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:a/test_one.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: internal".into()));
    let (report, result) = repo.proven("zut", Some("a"));
    assert_eq!(result, Err(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: internal".into())), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.stop_line.is_none(), "{}", report.text());
}

#[test]
fn a_fault_held_before_a_store_failure_is_still_named() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:a/test_one.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: internal".into()));
    repo.reads_window.calls_before_failure.store(1, Ordering::SeqCst);
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    let clock = AtomicU64::new(9);
    let (report, result) = repo.proven_on_clock("zut", None, &clock);
    let text = report.text();
    assert_eq!(result, Err(cjin_runner::RunFault::Failed("4:store not ready, nothing run: disk I/O error\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())), "{text}");
    assert!(repo.reads_window.failure_seen.load(Ordering::SeqCst), "{text}");
    assert!(report.findings.iter().any(|finding| finding == "cannot place test"), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "internal"), "{text}");
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{text}");
    assert!(!text.contains("not proven: zone:b"), "{text}");
    assert!(!text.contains("zone:b: its tests cannot be known"), "{text}");
    assert!(report.stop_line.is_none(), "{text}");
}

fn repo_with_zit_receipts_and_failure(row: &str) -> Repo {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (report, result) = repo.prove("zit", Some("a"), false, true);
    assert_eq!(result, Ok(()), "{row}: {}", report.text());
    assert_eq!(report.exit, 0, "{row}: {}", report.text());
    for word in ["zut", "zit"] {
        assert!(repo.store.latest_receipt("zone:a", word).unwrap().is_some(), "{row}: missing {word} receipt: {}", report.text());
    }
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:a/test_one.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    repo
}

fn proven_held_fault_before_ending(row: &str, faults: Vec<cjin_runner::RunFault>, expected: cjin_runner::RunFault, git_count: usize, outranks: bool) {
    let repo = repo_with_zit_receipts_and_failure(row);
    repo.file_of_faults.lock().unwrap().extend(faults);
    let (report, result) = repo.proven("zit", Some("a"));
    let text = report.text();
    assert_eq!(result, Err(expected), "{row}: {text}");
    assert_eq!(report.exit, 0, "{row}: {text}");
    assert_eq!(report.faults.iter().filter(|fault| fault.reason == "git").count(), git_count, "{row}: {text}");
    assert_eq!(report.faults.len(), git_count, "{row}: {text}");
    assert_eq!(report.faults_outrank(), outranks, "{row}: {text}");
    assert_eq!(report.findings.iter().filter(|finding| finding.contains("cannot place test")).count(), git_count, "{row}: {text}");
    assert!(repo.file_of_faults.lock().unwrap().is_empty(), "{row}: unconsumed file_of fault: {text}");
}

macro_rules! proven_ending_rows {
    ($( $name:ident: ($label:literal, $held:expr, $ending:expr, $git_count:expr, $outranks:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let ending = $ending;
                let mut faults = Vec::new();
                if $held {
                    faults.push(cjin_runner::RunFault::Failed("4:cannot place test\ntool fault: git; slower path: the same command once git answers".into()));
                }
                faults.push(ending.clone());
                proven_held_fault_before_ending($label, faults, ending, $git_count, $outranks);
            }
        )+
    };
}

proven_ending_rows! {
    bound_alone: ("bound alone", false, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Bound, "B".into()), 0, false),
    held_then_bound: ("held then bound", true, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Bound, "B".into()), 1, true),
    held_then_one: ("held then 1:", true, cjin_runner::RunFault::Failed("1:literal stop".into()), 1, true),
    held_then_unusable: ("held then unusable", true, cjin_runner::RunFault::Failed(cjin_store::Unusable::new("disk I/O error").to_string()), 1, true),
}

#[test]
fn proven_keeps_the_first_text_for_a_repeated_fault() {
    let row = "same git fault twice";
    let repo = repo_with_zit_receipts_and_failure(row);
    repo.file_of_faults.lock().unwrap().extend([
        cjin_runner::RunFault::Failed("4:first text\ntool fault: git; slower path: the same command once git answers".into()),
        cjin_runner::RunFault::Failed("4:second text\ntool fault: git; slower path: the same command once git answers".into()),
    ]);
    let (report, result) = repo.proven("zit", Some("a"));
    let text = report.text();
    assert_eq!(result, Err(cjin_runner::RunFault::Failed("4:first text\ntool fault: git; slower path: the same command once git answers".into())), "{row}: {text}");
    assert!(!text.contains("second text"), "{row}: {text}");
    assert!(!format!("{result:?}").contains("second text"), "{row}: {result:?}");
    assert!(report.faults.iter().filter(|fault| fault.reason == "git").count() <= 1, "{row}: {text}");
    assert!(repo.file_of_faults.lock().unwrap().is_empty(), "{row}: unconsumed file_of fault: {text}");
}

#[test]
fn proven_walks_the_zones_in_declared_order() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.default_zones = ["b", "a"].map(String::from).to_vec();
    let (report, result) = repo.proven("zut", None);
    let text = report.text();
    let stop = "not proven: zone:b zut has no receipt for its code. prove --level zut proves it.";
    assert_eq!(result, Ok(()), "{text}");
    assert_eq!(report.exit, 1, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{text}");
    assert!(report.findings.iter().any(|f| f == "not proven: zone:a zut has no receipt for its code. prove --level zut proves it."), "{text}");
    assert_eq!(text.lines().last(), Some(stop), "{text}");
}

#[test]
fn told_during_a_receipt_check_leaves_the_next_listing_unnamed() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:a/test_one.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:b", Some("b cannot be listed")).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Refused, "told to stop".into()));
    let (report, result) = repo.proven("zut", None);
    let text = report.text();
    let told = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";
    assert_eq!(result, Ok(()), "{text}");
    assert!(!text.contains("the last listing of py:b failed"), "{text}");
    assert_eq!(report.exit, 5, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(told), "{text}");
    assert_eq!(text.lines().last(), Some(told), "{text}");
}
