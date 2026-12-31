// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
use stand_ins::{id, Repo};

#[test]
fn failing_test_after_left_out_fault_ends_on_the_ran_line() {
    let mut repo = Repo::new();
    repo.roots.push("a/v2".into());
    for file in ["a/v2/test_v.py", "a/v2/test_w.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), "pass".into());
        repo.sparse.push(file.into());
    }
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    let text = report.text();
    let stop = "ran fail  0.01s py:a/test_one.py::test_one";
    let fault = "tool fault: left-out; slower path: prove in a folder that holds it: a/v2/test_v.py, a/v2/test_w.py, py:a/v2";
    assert_eq!(report.exit, 1, "{text}");
    assert_eq!(text.lines().last(), Some(stop), "{text}");
    assert!(text.lines().rev().nth(1).is_some_and(|line| line.ends_with("exit 1")), "{text}");
    assert!(text.lines().position(|line| line == fault).unwrap() < text.lines().count() - 2, "{text}");
    assert_eq!(text.lines().filter(|line| *line == stop).count(), 2, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{text}");
    assert!(report.json().contains(&format!("\"stop_line\":\"{stop}\"")), "{}", report.json());
}

#[test]
fn proven_partial_ends_on_one_not_proven_line() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.complete, "{}", initial.text());
    let (second, result) = repo.prove("zut", Some("b"), false, true);
    result.unwrap();
    assert_eq!(second.exit, 0, "{}", second.text());
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: "py:b/test_b.py::other", key: "stored", rows: &[], duration_ms: Some(1), platform: "test",
        outcome: "fail", output: "", caller: "prove", group: None, reason: None,
    }], &[]).unwrap();
    repo.file_of_error = Some(cjin_runner::RunFault::Failed(cjin_cases::ToolFault::new("placement", "list tests").error("cannot locate test file")));
    let (report, result) = repo.proven("zut", None);
    result.unwrap();
    let text = report.text();
    let stop = format!("not proven: zone:a zut: its receipt {} is partial: it holds 1 tests; the rest are not proven. prove --level zut proves it.", &receipt.id()[..12]);
    assert_eq!(report.exit, 1, "{text}");
    assert_eq!(text.lines().last(), Some(stop.as_str()), "{text}");
    assert!(text.lines().rev().nth(1).is_some_and(|line| line.ends_with("exit 1")), "{text}");
    let fault = "tool fault: placement; slower path: list tests";
    assert!(text.lines().position(|line| line == fault).unwrap() < text.lines().count() - 2, "{text}");
    assert_eq!(text.lines().filter(|line| line.contains("not proven: zone:a")).count(), 1, "{text}");
    assert!(!text.contains("finding: not proven:"), "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(stop.as_str()), "{text}");
    assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::NotProven]));
    assert!(report.json().contains(&format!("\"stop_line\":\"{stop}\"")), "{}", report.json());
}

#[test]
fn proven_unlistable_root_ends_on_the_listing_failure() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete);
    cjin_store::Inventories::save_failed_inventory(&repo.store, "py:a", "failure",
        &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", &repo.states["a/src.py"])], "a cannot be listed").unwrap();
    cjin_procedure::remember_listing(
        &repo.store, &cjin_repo::FileStates(repo.states.clone()), "py:a", Some("a cannot be listed"),
    ).unwrap();
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    let text = report.text();
    assert_eq!(report.exit, 1, "{text}");
    let stop = "zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (a cannot be listed). Fix what stopped it, then prove.";
    assert_eq!(text.lines().last(), Some(stop), "{text}");
    assert!(text.lines().rev().nth(1).is_some_and(|line| line.ends_with("exit 1")), "{text}");
    assert_eq!(report.stop_line.as_deref(), Some(stop), "{text}");
    assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Listing]));
    assert!(report.json().contains(&format!("\"stop_line\":\"{stop}\"")), "{}", report.json());
    assert!(!text.contains(&format!("finding: {stop}")), "{text}");
    let (plan, result) = repo.prove("zut", Some("a"), true, true);
    result.unwrap();
    let text = plan.text();
    assert_eq!(plan.stop_line, None, "{text}");
    assert!(text.lines().any(|line| line == format!("finding: {stop}")), "{text}");
}
