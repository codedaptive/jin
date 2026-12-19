// codechi:test rit
//! One test per fix of the k4 review (items 1 to 4) and per ruling 39, against the stand-ins.
mod stand_ins;
use cjin_store::{Observations, Receipts};
use stand_ins::{id, ran, Repo};

#[test]
fn a_file_ting_claimed_that_a_result_never_recorded_does_not_answer() {
    let mut repo = Repo::new();
    repo.states.insert("a/util.py".into(), "1".into());
    repo.base.insert("a/util.py".into(), "1".into());
    repo.reaches.insert("a/util.py".into(), vec!["a/test_one.py".into()]);
    repo.edit("a/src.py", "2");
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    repo.edit("a/src.py", "3");
    repo.edit("a/util.py", "2");
    let (both, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&both), [id("a/test_one.py")], "{}", both.text());
    repo.edit("a/src.py", "2");
    let (back, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&back), [id("a/test_one.py")], "a result recorded before a/util.py changed answered: {}", back.text());
    assert!(back.answered.is_empty());
}

#[test]
fn a_root_whose_listing_failed_blocks_its_level_and_writes_no_receipt() {
    let mut repo = Repo::new();
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zit", Some("a"), false, false);
    assert_ne!(report.exit, 0);
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{}", report.text());
    assert!(report.not_run.iter().any(|l| l.starts_with("zone:a zit: not run")), "{:?}", report.not_run);
    let (full, _) = repo.prove("zut", Some("a"), false, true);
    assert_ne!(full.exit, 0);
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "a failed listing gave a receipt");
}

#[test]
fn a_node_with_a_failed_root_runs_its_listed_picks() {
    let mut repo = Repo::new();
    repo.roots = vec!["a/good".into(), "a/bad".into()];
    repo.cargo_roots.clear();
    repo.faulting = vec!["py:a/bad".into()];
    for file in ["a/good/test_good.py", "a/bad/test_bad.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), "pass".into());
        repo.reaches.get_mut("a/src.py").unwrap().push(file.into());
    }
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zit", Some("a"), false, false);
    let test = id("a/good/test_good.py");
    assert!(report.ran.iter().any(|run| run.case.id == test), "{}", report.text());
    assert!(!repo.store.observations_of(&[test]).unwrap().is_empty(), "{}", report.text());
    assert!(report.not_run.iter().any(|line| line.contains("did not hold") && line.contains("the listing of py:a/bad failed")), "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
}

#[test]
fn plan_lists_the_listed_picks_beside_the_unknown_line() {
    let mut repo = Repo::new();
    repo.roots = vec!["a/good".into(), "a/bad".into()];
    repo.cargo_roots.clear();
    repo.broken = vec!["py:a/bad".into()];
    for file in ["a/good/test_good.py", "a/bad/test_bad.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), "pass".into());
        repo.reaches.get_mut("a/src.py").unwrap().push(file.into());
    }
    repo.edit("a/src.py", "2");
    assert!(repo.prove("zut", Some("a"), false, false).1.is_err());
    let (report, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    assert!(report.planned.iter().any(|line| line.contains("zone:a zut: its tests cannot be known: the last listing of py:a/bad failed")), "{}", report.text());
    assert!(report.planned.iter().any(|line| line.contains("zone:a zut: the tests in a/good/test_good.py (")), "{}", report.text());
    assert!(!report.planned.iter().any(|line| line.contains("a/bad/test_bad.py") || line.contains(&id("a/bad/test_bad.py"))), "{}", report.text());
    assert!(!report.planned.iter().any(|line| line.contains("no test")), "{}", report.text());
    let size = report.size.as_ref().unwrap();
    assert!(size.contains("py:a/bad (its listing failed)"), "{size}");
    assert!(!size.contains("no test"), "{size}");
}

#[test]
fn plan_leaves_out_a_stored_failure_inside_a_failed_root() {
    let mut repo = Repo::new();
    repo.roots = vec!["a/good".into(), "a/bad".into()];
    repo.cargo_roots.clear();
    for file in ["a/good/test_good.py", "a/bad/test_bad.py", "a/bad/test_peer.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), if file == "a/bad/test_bad.py" { "fail" } else { "pass" }.into());
        repo.reaches.get_mut("a/src.py").unwrap().push(file.into());
    }
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == id("a/bad/test_bad.py") && run.outcome == "fail"), "{}", first.text());
    assert!(!repo.store.observations_of(&[id("a/bad/test_bad.py")]).unwrap().is_empty());
    repo.edit("a/bad/test_peer.py", "2");
    repo.broken = vec!["py:a/bad".into()];
    assert!(repo.prove("zut", Some("a"), false, false).1.is_err());
    let (report, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    assert!(report.planned.iter().any(|line| line.contains("its tests cannot be known") && line.contains("py:a/bad")), "{}", report.text());
    assert!(!report.planned.iter().any(|line| line.contains(&format!("{}, if it is a test of this level", id("a/bad/test_bad.py")))), "{}", report.text());
}

#[test]
fn the_repository_node_takes_its_changed_zones_from_its_own_receipt() {
    let mut repo = Repo::new();
    repo.states.insert("a/api.py".into(), "1".into());
    repo.base.insert("a/api.py".into(), "1".into());
    repo.reaches.get_mut("a/src.py").unwrap().retain(|t| t != "top/test_all.py");
    repo.reaches.insert("a/api.py".into(), vec!["top/test_all.py".into()]);
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("rit", None, false, false);
    assert!(ran(&first).contains(&id("top/test_all.py")), "{}", first.text());
    repo.edit("a/src.py", "3");
    repo.prove("zit", Some("a"), false, false).1.unwrap();
    repo.base.insert("a/src.py".into(), "3".into());
    let (later, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&later), [id("top/test_all.py")], "zone a changed since the repository receipt: {} {:?}", later.text(), later.receipts);
    let root = repo.store.latest_receipt("repo", "rit").unwrap().unwrap();
    let zone = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap();
    assert!(root.children.contains(&zone.id()), "the repository's receipt does not rely on zone a's");
}

#[test]
fn a_changed_declared_outside_file_puts_its_tests_in_scope() {
    let mut repo = Repo::new();
    repo.outside.insert("/outside/data".into(), "1".into());
    repo.reads.insert(id("a/test_three.py"), vec!["/outside/data".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.outside.insert("/outside/data".into(), "2".into());
    let (report, _) = repo.prove("zut", None, false, false);
    assert_eq!(ran(&report), [id("a/test_three.py")], "{}", report.text());
}

#[test]
fn a_receipt_the_store_refuses_ends_by_its_reason() {
    let rows = [
        ("exit table, 4.21: disputed", "py:a/test_one.py::test_one is disputed: a run of the same code did not pass.", 1, false),
        ("exit table, 12.2: no longer holds", "the receipt below it, 0123456789ab, no longer holds.", 5, false),
        ("exit table, 4.21: other refusal", "something the store would not keep.", 4, true),
    ];
    let mut failures = Vec::new();
    for (row, text, exit, fault) in rows {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.refuse = Some(text.into());
            repo.edit("a/src.py", "2");
            let (report, _) = repo.prove("zut", Some("a"), false, false);
            assert_eq!(ran(&report), [id("a/test_one.py")], "{row}");
            assert_eq!(report.exit, exit, "{row}: {}", report.text());
            assert_eq!(!report.faults.is_empty(), fault, "{row}: {}", report.text());
            assert_eq!(report.text().lines().last().unwrap().starts_with("tool fault: "), fault, "{row}: {}", report.text());
            assert!(report.findings.iter().any(|f| f.starts_with("zone:a zut: the store refused its receipt") && f.contains(text)),
                "{row}: {:?}", report.findings);
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn r39_an_uncertain_reach_is_checked_against_what_the_test_was_seen_to_read() {
    let mut repo = Repo::new();
    repo.reads.insert(id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    let fresh = "py:a/test_three.py::fresh".to_string();
    repo.outcomes.insert(fresh.clone(), "pass".into());
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.uncertain = vec!["a/test_three.py".into(), "a/test_one.py".into()];
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    let mut ran = ran(&report);
    ran.sort();
    assert_eq!(ran, [id("a/test_one.py"), fresh], "{}", report.text());
    repo.uncertain.clear();
    repo.edit("a/src.py", "3");
    let (sure, _) = repo.prove("zut", Some("a"), false, false);
    assert!(stand_ins::ran(&sure).contains(&id("a/test_three.py")), "a reach Ting is sure of did not select: {}", sure.text());
}
