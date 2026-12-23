// codechi:test zit
mod stand_ins;

use cjin_repo::FileStates;
use cjin_store::{History, Receipts};
use stand_ins::Repo;

#[test]
fn an_unlistable_root_leaves_its_node_without_a_receipt() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.failing = repo.roots.iter().map(|root| format!("py:{root}")).collect();
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 1, "{}", initial.text());

    repo.edit("Makefile", "2");
    let states = FileStates(repo.states.clone());
    let notes = repo.store.findings().unwrap();
    for root in &repo.roots {
        let prefix = format!("py:{root}\t{}\t", states.code_hash(&[root.clone()]));
        assert!(notes.iter().any(|(kind, message)| kind == "listing"
            && message.strip_prefix(&prefix).is_some_and(|why| !why.is_empty())),
            "missing current failed listing for {root}: {notes:?}");
    }

    let (report, result, writes) = repo.counted_prove("zut", Some("a"), false);
    result.unwrap();
    let (again, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}; writes: {writes:?}", report.text());
    assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{writes:?}");
    assert!(again.receipts.is_empty(), "{}", again.text());
    assert!(!again.findings.iter().any(|finding| finding.contains("holds; receipt")), "{}", again.text());
    assert_eq!(again.exit, 1, "{}", again.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "receipt for zone:a");
}

#[test]
fn a_receipt_is_not_answered_for_a_node_whose_listing_failed() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zit", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("zone:a zut receipt");
    let id = receipt.id();

    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("a cannot be listed")).unwrap();
    let (report, result, writes) = repo.counted_prove("zit", Some("a"), false);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{writes:?}");
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a ")), "{}", report.text());
    assert_eq!(report.held, 0, "{}", report.text());
    assert!(!report.text().lines().any(|line| line.starts_with("held zone:a")), "{}", report.text());
    assert!(report.not_run.iter().any(|line| line.contains("zut did not hold in zone:a (the listing of py:a failed)")), "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().id(), id);
}

#[test]
fn a_new_level_listing_timeout_blocks_the_stored_level() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());

    repo.faulting = vec!["py:a".into()];
    let (report, result, writes) = repo.counted_prove("zit", Some("a"), false);
    result.unwrap();
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.text().contains("listing-timeout"), "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a ")), "{}", report.text());
    assert_eq!(report.held, 0);
    assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{writes:?}");
}

#[test]
fn a_new_level_swift_listing_failure_blocks_the_stored_level() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots.clear();
    repo.swift_roots = vec!["a".into()];
    let file = "a/Tests/ShopTests/CartTests.swift";
    let test = "sw:a/Tests/ShopTests/CartTests.swift::ShopTests.CartTests/testCart";
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.declared.push((file.into(), "zut".into()));
    repo.outcomes.insert(test.into(), "pass".into());
    repo.inline.insert(test.into(), file.into());
    let zit_file = "a/Tests/ShopTests/IntegrationTests.swift";
    let zit_test = "sw:a/Tests/ShopTests/IntegrationTests.swift::ShopTests.IntegrationTests/testCart";
    repo.states.insert(zit_file.into(), "1".into());
    repo.base.insert(zit_file.into(), "1".into());
    repo.declared.push((zit_file.into(), "zit".into()));
    repo.outcomes.insert(zit_test.into(), "pass".into());
    repo.inline.insert(zit_test.into(), zit_file.into());
    repo.reaches.get_mut("a/src.py").unwrap().push(zit_file.into());
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    assert!(repo.listed.lock().unwrap().iter().any(|root| root == "sw:a"));
    repo.listed.lock().unwrap().clear();

    let source = "sw:a/Tests/ShopTests".to_string();
    repo.failing = vec![source.clone()];
    let (report, result, writes) = repo.counted_prove("zit", Some("a"), false);
    result.unwrap();
    assert!(repo.listed.lock().unwrap().contains(&source), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a ")), "{}", report.text());
    assert_eq!(report.held, 0, "{}", report.text());
    assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{writes:?}");
    let notes = repo.store.findings().unwrap();
    assert!(!notes.iter().any(|(kind, message)| kind == "listing" && message.starts_with(&format!("{source}\t"))), "{notes:?}");
}

#[test]
fn a_hold_is_reported_once_on_every_exit_from_the_walk() {
    for stopped in [true, false] {
        let mut repo = Repo::new();
        repo.cargo_roots.clear();
        repo.edit("a/src.py", "2");
        let (initial, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert_eq!(initial.exit, 0, "stopped={stopped}: {}", initial.text());
        assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "stopped={stopped}");

        repo.edit("b/src.py", "2");
        if stopped {
            repo.stopping.push("py:b".into());
        }
        let (report, result) = repo.prove("zut", None, false, false);
        result.unwrap();
        assert_eq!(report.stopped, stopped, "stopped={stopped}: {}", report.text());
        let holds = report.receipts.iter().filter(|line| line.starts_with("zone:a zut: receipt ")).count();
        assert_eq!(holds, 1, "stopped={stopped}: {}", report.text());
    }
}

#[test]
fn listed_picks_still_run_beside_an_unlistable_root() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/test_b.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b"), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().is_none(), "{}", report.text());
}
