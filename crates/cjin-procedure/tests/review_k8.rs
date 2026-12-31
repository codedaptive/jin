// codechi:test rit
//! One test per fix of the k8 review that the procedure carries, against the stand-ins; each fails on the k8 code.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn a_lone_undeclared_test_above_the_zones_runs_when_nothing_else_is_picked() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("lib/test_lone.py".into(), "1".into());
    }
    repo.undeclared = vec!["lib/test_lone.py".into()];
    repo.outcomes.insert(id("lib/test_lone.py"), "pass".into());
    repo.edit("lib/test_lone.py", "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("lib/test_lone.py declares no level")), "{}", report.text());
    assert!(ran(&report).contains(&id("lib/test_lone.py")), "{}", report.text());
    assert!(repo.store.latest_receipt("repo", "rit").unwrap().is_some());
}

#[test]
fn a_full_proof_of_one_zone_does_not_refuse_a_test_outside_it() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("lib/test_loose.py".into(), "1".into());
    }
    repo.declared = vec![("lib/test_loose.py".into(), "zut".into())];
    repo.outcomes.insert(id("lib/test_loose.py"), "pass".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "an unplaced test outside the zone refused its full run: {:?}", proved.err());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn the_tests_above_the_zones_are_collected_as_exactly_the_files_selected() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("top/test_other.py".into(), "1".into());
    }
    repo.declared = vec![("top/test_other.py".into(), "rit".into())];
    repo.outcomes.insert(id("top/test_other.py"), "pass".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&id("top/test_all.py")), "{}", report.text());
    let listed = repo.listed.lock().unwrap().clone();
    assert!(listed.contains(&"py:top/test_all.py".to_string()), "{listed:?}");
    assert!(!listed.iter().any(|source| source == "py:top" || source == "py:"), "a folder was collected, siblings and all: {listed:?}");
}

#[test]
fn one_runners_current_listing_does_not_stand_for_another_runners_stale_one() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    let inline = "rs:a/unit/lib::tests::inside".to_string();
    repo.inline.insert(inline.clone(), "a/src.py".into());
    repo.outcomes.insert(inline, "pass".into());
    repo.reads.insert(id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.uncertain = vec!["a/test_three.py".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!report.findings.iter().any(|f| f.starts_with("a/test_three.py: reached only through uncertain edges")),
        "the cargo root's listing is stale, yet the file was spared before listing on pytest's alone: {}", report.text());
}

#[test]
fn plan_spares_a_doubtful_test_as_the_run_does() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.cargo_roots.clear();
    let second = "py:a/test_three.py::second".to_string();
    repo.outcomes.insert(second.clone(), "fail".into());
    repo.reads.insert(id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.reads.insert(second.clone(), vec!["a/data.txt".into()]);
    let (full, _) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(full.exit, 1, "{}", full.text());
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.uncertain = vec!["a/test_three.py".into()];
    repo.edit("a/src.py", "2");
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    let (run, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&run), [id("a/test_one.py"), second], "{}", run.text());
    let size = plan.size.clone().unwrap_or_default();
    assert!(size.starts_with("size: this proof would run 2 tests,"), "--plan counted a test the run spares: {size}");
}

#[test]
fn r57_what_a_test_is_built_from_is_never_a_read_outside_its_zone() {
    let mut repo = Repo::new();
    repo.compiled.insert(id("a/test_one.py"), vec!["b/src.py".into()]);
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    let (second, _) = repo.prove("zut", Some("a"), false, false);
    assert!(!ran(&second).contains(&id("a/test_one.py")), "{}", second.text());
    assert!(second.answered.iter().any(|(case, answer)| case.id == id("a/test_one.py") && answer.outcome == "pass")
        || repo.store.latest_receipt("zone:a", "zut").unwrap().is_some_and(|receipt|
            receipt.tests.iter().any(|t| t.test == id("a/test_one.py") && t.outcome == "pass")), "{}", second.text());
    assert_eq!(second.exit, 0, "{}", second.text());
    for report in [&first, &second] {
        assert!(!report.findings.iter().any(|f| f.contains("reads b/src.py")), "a compile input was reported as a read: {}", report.text());
    }
}
