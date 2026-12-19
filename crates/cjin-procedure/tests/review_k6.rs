// codechi:test rit
//! One test per fix of the k6 review (list one, items 1 to 5), against the stand-ins.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn r43_a_failure_a_partial_receipt_left_out_is_checked_before_the_receipt_is_trusted() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    let partial = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("a receipt");
    assert!(!partial.complete);
    repo.outcomes.insert(id("a/test_three.py"), "fail".into());
    let (full, _) = repo.prove("zut", Some("a"), false, true);
    assert!(ran(&full).contains(&id("a/test_three.py")), "{}", full.text());
    assert_eq!(full.exit, 1, "{}", full.text());
    let (again, _) = repo.prove("zut", Some("a"), false, false);
    assert!(again.receipts.is_empty(), "the partial receipt was trusted over a stored failure: {}", again.text());
    assert!(again.answered.iter().any(|(case, answer)| case.id == id("a/test_three.py") && answer.outcome == "fail"),
        "the stored failure did not answer: {}", again.text());
    assert_eq!(again.exit, 1, "{}", again.text());
}

#[test]
fn a_root_written_with_a_dot_or_a_slash_loses_no_test_and_a_full_run_certifies_them() {
    for roots in [vec!["."], vec!["./a/", "b/", "top"]] {
        let mut repo = Repo::new();
        repo.roots = roots.iter().map(|r| r.to_string()).collect();
        let (report, proved) = repo.prove("zit", Some("a"), false, true);
        proved.unwrap();
        let mut ran = ran(&report);
        ran.sort();
        assert_eq!(ran, [id("a/test_one.py"), id("a/test_three.py"), id("a/test_two.py")], "{roots:?}: {}", report.text());
        let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().expect("a receipt");
        assert_eq!(receipt.tests.len(), 1, "{roots:?}");
    }
}

#[test]
fn a_shared_root_is_listed_no_wider_than_the_zone() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    let pytest: Vec<String> = repo.listed.lock().unwrap().iter().filter(|s| s.starts_with("py:")).cloned().collect();
    assert_eq!(pytest, ["py:a"], "the root at the top was collected whole for zone a");
}

#[test]
fn an_uncertain_file_whose_listed_tests_qualify_is_left_alone_before_anything_is_listed() {
    let mut repo = Repo::new();
    repo.zones = vec![("c".into(), vec!["c".into()])];
    repo.listing_rows = true;
    repo.roots.push("c/tests".into());
    for map in [&mut repo.states, &mut repo.base] {
        map.extend([("c/lib.py".to_string(), "1".to_string()), ("c/tests/test_c.py".to_string(), "1".to_string())]);
    }
    repo.declared = vec![("c/tests/test_c.py".into(), "zut".into())];
    repo.outcomes.insert(id("c/tests/test_c.py"), "pass".into());
    repo.reads.insert(id("c/tests/test_c.py"), vec!["c/data.txt".into()]);
    repo.prove("zut", Some("c"), false, true).1.unwrap();
    let before = repo.listed.lock().unwrap().clone();
    assert_eq!(before, ["py:c/tests"]);
    repo.reaches.insert("c/lib.py".into(), vec!["c/tests/test_c.py".into()]);
    repo.uncertain = vec!["c/tests/test_c.py".into()];
    repo.edit("c/lib.py", "2");
    let (report, _) = repo.prove("zut", Some("c"), false, false);
    assert!(ran(&report).is_empty(), "{}", report.text());
    assert_eq!(*repo.listed.lock().unwrap(), before, "a root was listed for an uncertain file ruling 39 leaves alone: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn r45_an_empty_file_of_another_level_does_not_refuse_the_level_asked_for() {
    let mut repo = Repo::new();
    repo.states.insert("a/test_wide.py".into(), "1".into());
    repo.declared = vec![("a/test_wide.py".into(), "rit".into())];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn r45_an_empty_file_under_a_root_at_the_top_is_named() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    repo.cargo_roots.clear();
    repo.states.insert("a/test_new.py".into(), "1".into());
    repo.declared = vec![("a/test_new.py".into(), "zut".into())];
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("a/test_new.py declares level zut, but the runner lists no test in it")), "{}", report.text());
}

#[test]
fn a_file_a_sparse_checkout_leaves_out_still_exists() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/util.py".into(), "1".into());
    }
    repo.probes.insert(id("a/test_one.py"), vec!["a/util.py".into()]);
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    repo.sparse = vec!["a/util.py".into()];
    let (again, _) = repo.prove("zut", Some("a"), false, false);
    assert!(!ran(&again).contains(&id("a/test_one.py")), "{}", again.text());
    assert!(again.answered.iter().any(|(case, answer)| case.id == id("a/test_one.py") && answer.outcome == "pass")
        || repo.store.latest_receipt("zone:a", "zut").unwrap().is_some_and(|receipt|
            receipt.tests.iter().any(|t| t.test == id("a/test_one.py") && t.outcome == "pass")), "{}", again.text());
    assert_eq!(again.exit, 0, "{}", again.text());
}

#[test]
fn a_lock_file_read_never_makes_a_result_stale() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/Cargo.lock".into(), "1".into());
    }
    repo.reads.insert(id("a/test_one.py"), vec!["a/src.py".into(), "a/Cargo.lock".into()]);
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    repo.edit("a/Cargo.lock", "2");
    let (second, _) = repo.prove("zut", Some("a"), false, false);
    assert!(!ran(&second).contains(&id("a/test_one.py")), "a changed lock file made a result stale: {}", second.text());
    assert_eq!(second.exit, 0, "{}", second.text());
}
