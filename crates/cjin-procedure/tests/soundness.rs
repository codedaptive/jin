// codechi:test rit
//! One test per fix of the k4 review (items 1 to 4) and per ruling 39, against the stand-ins.
mod stand_ins;
use cjin_store::Receipts;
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
fn adding_a_file_to_a_declared_folder_invalidates_the_receipt() {
    for during_run in [false, true] {
        let mut repo = Repo::new();
        repo.outside.insert("/outside/data".into(), "1".into());
        repo.folders.get_mut().unwrap().insert("/outside".into(), "data".into());
        repo.reads.insert(id("a/test_three.py"), vec!["/outside/data".into()]);
        if during_run {
            repo.change_folder = Some(("/outside".into(), "data,new".into()));
        }
        repo.prove("zut", Some("a"), false, true).1.unwrap();
        if !during_run {
            repo.folders.get_mut().unwrap().insert("/outside".into(), "data,new".into());
        }
        let (report, checked) = repo.proven("zut", Some("a"));
        checked.unwrap();
        assert_eq!(report.exit, 1, "during_run={during_run}: {}", report.text());
        assert!(report.findings.iter().any(|line| line.contains("/outside")), "{}", report.text());
    }
}

#[test]
fn adding_a_file_between_calls_reruns_the_declared_folder_reader() {
    let mut repo = Repo::new();
    repo.folders.get_mut().unwrap().insert("/outside".into(), "data".into());
    repo.reads.insert(id("a/test_three.py"), vec!["/outside".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.folders.get_mut().unwrap().insert("/outside".into(), "data,new".into());
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_three.py")], "{}", report.text());
}

#[test]
fn a_receipt_the_store_refuses_is_a_tool_fault() {
    let mut repo = Repo::new();
    repo.refuse = true;
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(!report.faults.is_empty(), "{}", report.text());
    assert!(report.text().lines().last().unwrap_or_default().starts_with("tool fault: "), "{}", report.text());
    assert!(report.findings.iter().any(|f| f.starts_with("zone:a zut: the store refused its receipt")), "{:?}", report.findings);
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
