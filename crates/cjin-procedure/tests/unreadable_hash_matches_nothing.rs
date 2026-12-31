// codechi:test zit
mod stand_ins;

use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use cjin_rows::{Row, NODE, WT};
use cjin_store::{History, Inventories, Observations, Receipt, Receipts, SavedRun};
use stand_ins::{id, Repo};
use std::collections::BTreeMap;

fn unreadable_repo() -> Repo {
    let mut repo = Repo::new();
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/input.txt".into(), "unreadable:3:x".into());
    }
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into(), "top".into()];
    repo
}

fn zone_code(repo: &Repo) -> String {
    FileStates(repo.states.clone()).code_hash(&["a".into()])
}

fn save_unreadable_receipt(repo: &Repo) {
    let receipt = Receipt {
        node: "zone:a".into(), level: "zut".into(), code: zone_code(repo),
        files: BTreeMap::new(), outside: BTreeMap::new(), tests: vec![], children: vec![], complete: true,
    };
    repo.save_receipt_now(&receipt);
}

#[test]
fn prove_does_not_save_or_reuse_a_receipt_for_unreadable_code() {
    let mut repo = unreadable_repo();
    repo.edit("a/src.py", "2");
    for test in [id("a/test_one.py"), id("a/test_three.py")] {
        repo.reads.insert(test, vec!["a/input.txt".into()]);
    }
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(!first.ran.is_empty(), "{}", first.text());
    assert!(first.ran.iter().all(|run| run.outcome == "pass"), "{}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", first.text());
    assert!(first.text().contains("has no receipt in zone:a: a file it holds is unreadable"), "{}", first.text());
    let (second, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(!second.ran.is_empty(), "{}", second.text());
}

#[test]
fn prove_names_the_unreadable_path_and_its_reading_tests_once() {
    let mut repo = unreadable_repo();
    repo.edit("a/src.py", "2");
    repo.declared.push(("a/test_four.py".into(), "zut".into()));
    repo.outcomes.insert(id("a/test_four.py"), "pass".into());
    repo.states.insert("a/test_four.py".into(), "ab00000000000000000000000000000000000005".into());
    repo.base.insert("a/test_four.py".into(), "ab00000000000000000000000000000000000005".into());
    repo.blobs.insert("ab00000000000000000000000000000000000005".into(), "# codechi:test zut\npass\n".into());
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("b/other.txt".into(), "unreadable:3:y".into());
    }
    repo.reads.insert(id("a/test_one.py"), vec!["a/input.txt".into(), "b/other.txt".into()]);
    repo.reads.insert(id("a/test_three.py"), vec!["a/input.txt".into()]);
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    let text = report.text();
    let other: Vec<_> = text.lines().filter(|line| line.contains("b/other.txt is unreadable")).collect();
    assert_eq!(other.len(), 1, "{text}");
    assert_eq!(other[0], format!("finding: b/other.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: {}.", id("a/test_one.py")), "{text}");
    for test in [id("a/test_one.py"), id("a/test_three.py"), id("a/test_four.py")] {
        assert!(report.ran.iter().any(|run| run.case.id == test && run.outcome == "pass"), "{text}");
    }
    let named: Vec<_> = text.lines().filter(|line| line.contains("a/input.txt is unreadable")).collect();
    assert_eq!(named.len(), 1, "{text}");
    assert_eq!(named[0], "finding: a/input.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a/test_one.py::test_one, py:a/test_three.py::test_three.", "{text}");
    let lines: Vec<_> = text.lines().collect();
    let holder = lines.iter().position(|line| line.contains("zut has no receipt in zone:a: a file it holds is unreadable")).unwrap();
    let named_at = lines.iter().position(|line| *line == named[0]).unwrap();
    let other_at = lines.iter().position(|line| *line == other[0]).unwrap();
    assert_eq!(named_at, holder + 1, "{text}");
    assert!(other_at > named_at, "{text}");
    assert_eq!(lines.iter().rposition(|line| line.starts_with("finding: ")), Some(other_at), "{text}");
    assert!(lines.iter().enumerate().filter(|(_, line)| line.contains("zone:a")).all(|(at, _)| at < other_at), "{text}");
}

#[test]
fn prove_names_a_path_on_its_holder_when_a_later_zone_reads_it() {
    let mut repo = unreadable_repo();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("top/x.txt".into(), "unreadable:3:z".into());
    }
    repo.reads.insert(id("b/test_b.py"), vec!["a/input.txt".into(), "top/x.txt".into()]);
    let (report, result) = repo.prove("zut", None, false, true);
    result.unwrap();
    let text = report.text();
    assert!(report.ran.iter().any(|run| run.case.id == id("b/test_b.py")), "{text}");
    let lines: Vec<_> = text.lines().collect();
    let named: Vec<_> = lines.iter().enumerate().filter(|(_, line)| line.contains("a/input.txt is unreadable")).collect();
    assert_eq!(named.len(), 1, "{text}");
    assert_eq!(*named[0].1, "finding: a/input.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:b/test_b.py::test_b.", "{text}");
    let holder = lines.iter().position(|line| line.contains("zut has no receipt in zone:a: a file it holds is unreadable")).unwrap();
    assert_eq!(named[0].0, holder + 1, "{text}");
    let guard = "finding: top/x.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:b/test_b.py::test_b.";
    assert_eq!(lines.iter().filter(|line| **line == guard).count(), 1, "{text}");
    let guard_at = lines.iter().position(|line| *line == guard).unwrap();
    assert_ne!(guard_at, named[0].0 + 1, "{text}");
    assert!(lines[named[0].0 + 1].starts_with("finding: "), "{text}");
    assert_eq!(lines.iter().rposition(|line| line.starts_with("finding: ")), Some(guard_at), "{text}");
}

#[test]
fn prove_names_an_unreadable_path_when_stopped_before_its_holder() {
    let mut repo = unreadable_repo();
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/input.txt".into(), "1".into());
        states.insert("b/other.txt".into(), "unreadable:3:y".into());
    }
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.reads.insert(id("a/test_one.py"), vec!["b/other.txt".into()]);
    repo.errors.insert(id("a/test_three.py"), cjin_runner::RunFault::Stopped(
        cjin_runner::StopKind::Bound,
        cjin_runner::stopped_at_bound("py:a/test_three.py::test_three", std::time::Duration::from_secs(1)),
    ).into());
    let (report, result) = repo.prove("zut", None, false, true);
    result.unwrap();
    let text = report.text();
    assert!(report.ran.iter().any(|run| run.case.id == id("a/test_one.py")), "{text}");
    assert!(report.stop_kind.contains(&cjin_report::StopKind::Bound), "{text}");
    assert!(!text.contains("zut has no receipt in zone:b"), "{text}");
    let named: Vec<_> = text.lines().filter(|line| line.contains("b/other.txt is unreadable")).collect();
    assert_eq!(named, ["finding: b/other.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a/test_one.py::test_one."], "{text}");
}

#[test]
fn prove_does_not_hold_a_preexisting_unreadable_receipt() {
    let repo = unreadable_repo();
    save_unreadable_receipt(&repo);
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(!report.ran.is_empty(), "{}", report.text());
}

#[test]
fn proven_does_not_hold_a_preexisting_unreadable_receipt() {
    let repo = unreadable_repo();
    save_unreadable_receipt(&repo);
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert!(report.text().contains("not proven: zone:a"), "{}", report.text());
}

#[test]
fn remember_listing_saves_an_unreadable_failure_that_never_answers() {
    let repo = unreadable_repo();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("why")).unwrap();
    let findings = repo.store.findings().unwrap();
    assert!(findings.iter().any(|(kind, note)| kind == "listing" && note == "py:a\tunreadable:none\twhy"), "{findings:?}");
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert!(!report.text().contains("the last listing of py:a failed"), "{}", report.text());
}

#[test]
fn remember_listing_keeps_roles_for_unreadable_clean_code_that_never_answers() {
    let repo = unreadable_repo();
    let roles = FileRoles(BTreeMap::from([("a/test_one.py".into(), FileRole::TestFile)]));
    repo.materialise();
    repo.with_world(|world| cjin_procedure::remember_listing_note(
        world.store, world.repo, world.top, &FileStates(repo.states.clone()), "py:a", None, Some(&roles),
    )).unwrap();
    let findings = repo.store.findings().unwrap();
    let note = &findings.iter().rev().find(|(kind, note)| kind == "listing" && note.starts_with("py:a\t")).unwrap().1;
    let fields: Vec<_> = note.split('\t').collect();
    assert_eq!(fields.len(), 5, "{note:?}");
    assert_eq!(fields[1], cjin_rows::NO_READS);
    assert!(cjin_rows::never_equal(fields[1]), "{note:?}");
    assert_eq!(fields[2], "");
    assert_eq!(fields[3], roles.note_field());
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert!(!report.text().contains("the last listing of py:a failed"), "{}", report.text());
}

#[test]
fn proven_does_not_match_a_preexisting_unreadable_listing() {
    let repo = unreadable_repo();
    let note = format!("py:a\t{}\twhy", zone_code(&repo));
    repo.store.save_feedback("listing", &["py:a".into()], &note).unwrap();
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert!(!report.text().contains("the last listing of py:a failed"), "{}", report.text());
}

#[test]
fn proven_keeps_a_readable_listing_failure_after_an_unreadable_clear() {
    let mut repo = unreadable_repo();
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/input.txt".into(), "1".into());
    }
    repo.store.save_failed_inventory("py:a", "failure", &[Row::new(WT, "a/input.txt", "1")], "1:why").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("why")).unwrap();
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/input.txt".into(), "unreadable:3:x".into());
    }
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", None).unwrap();
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/input.txt".into(), "1".into());
    }
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert!(report.text().contains("the last listing of py:a failed"), "{}", report.text());
}

#[test]
fn proven_keeps_an_inner_listing_failure_past_a_stored_unreadable_clear() {
    let mut repo = unreadable_repo();
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/input.txt".into(), "1".into());
        states.insert("a/sub/inner.txt".into(), "1".into());
    }
    repo.roots.push("a/sub".into());
    repo.store.save_failed_inventory("py:a/sub", "failure", &[Row::new(WT, "a/sub/inner.txt", "1")], "1:boom").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a/sub", Some("boom")).unwrap();
    repo.store.save_feedback("listing", &["py:a".into()], "py:a\tunreadable:3:x\t").unwrap();
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert!(report.text().contains("the last listing of py:a/sub failed for the files it holds now (boom)"), "{}", report.text());
}

#[test]
fn holding_keys_rejects_a_stored_result_with_unreadable_node_code() {
    let mut repo = unreadable_repo();
    let test = id("a/test_one.py");
    repo.edit("a/test_one.py", "2");
    let states = FileStates(repo.states.clone());
    let rows = [Row::new(NODE, "zone:a", zone_code(&repo))];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &rows, duration_ms: Some(1), platform: "test",
        outcome: "pass", output: "", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    let keys = repo.with_world(|world| cjin_procedure::holding_keys(
        world.config, world.top, world.repo, &states, world.rows, world.runners, world.store, &test,
    )).unwrap();
    assert!(keys.is_empty(), "{keys:?}");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.ran.iter().any(|run| run.case.id == test), "{}", report.text());
}
