// codechi:test rit
//! One test per fix of the k5 review (items 1 to 4), against the stand-ins.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn r43_an_uncertain_test_whose_failure_is_stored_is_answered_by_it() {
    let mut repo = Repo::new();
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.uncertain = vec!["a/test_three.py".into()];
    repo.reads.insert(id("a/test_three.py"), vec!["a/other.txt".into()]);
    repo.outcomes.insert(id("a/test_three.py"), "fail".into());
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert!(ran(&first).contains(&id("a/test_three.py")), "{}", first.text());
    assert_eq!(first.exit, 1);
    let (again, _) = repo.prove("zut", Some("a"), false, false);
    assert!(again.answered.iter().any(|(case, answer)| case.id == id("a/test_three.py") && answer.outcome == "fail"),
        "the stored failure was filtered away: {}", again.text());
    assert_eq!(again.exit, 1, "{}", again.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "a receipt was written over a stored failure");
}

/// The run spares a test above the zones reached only through uncertain edges; the plan, which lists nothing, does
/// not spare it from a listing of its root, since the run lists exactly its file (the k9 review: every source that
/// applies must have a current listing of its own), and says its count is not yet known.
#[test]
fn an_uncertain_reach_stays_uncertain_when_it_selects_a_test_above_the_zones() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.uncertain = vec!["top/test_all.py".into()];
    repo.reads.insert(id("top/test_all.py"), vec!["top/data.txt".into()]);
    repo.prove("rit", None, false, true).1.unwrap();
    repo.edit("a/src.py", "2");
    let (plan, _) = repo.prove("rit", None, true, false);
    assert!(!plan.findings.iter().any(|l| l.starts_with("top/test_all.py: reached only through uncertain edges")),
        "a listing of the root stood for the file's own: {:?}", plan.findings);
    assert!(plan.size.clone().unwrap_or_default().contains("top/test_all.py"), "{:?}", plan.size);
    let (report, _) = repo.prove("rit", None, false, false);
    assert!(!ran(&report).contains(&id("top/test_all.py")), "a test reached only uncertainly ran: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn zone_claims_accumulate_like_file_claims() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("b/api.py".into(), "1".into());
    }
    repo.reaches.insert("b/src.py".into(), vec!["b/test_b.py".into()]);
    repo.reaches.insert("b/api.py".into(), vec!["top/test_all.py".into()]);
    repo.reads.insert(id("top/test_all.py"), Vec::new());
    repo.edit("a/src.py", "2");
    let (first, _) = repo.prove("rit", None, false, false);
    assert!(ran(&first).contains(&id("top/test_all.py")), "{}", first.text());
    repo.edit("a/src.py", "3");
    repo.edit("b/src.py", "2");
    let (second, _) = repo.prove("rit", None, false, false);
    assert!(ran(&second).contains(&id("top/test_all.py")), "{}", second.text());
    repo.edit("a/src.py", "2");
    let (third, _) = repo.prove("rit", None, false, false);
    assert!(ran(&third).contains(&id("top/test_all.py")),
        "a result recorded with zone b at its first code answered for zone b's second: {}", third.text());
}

#[test]
fn a_file_left_out_of_a_sparse_checkout_is_judged_by_its_index_entry() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/util.py".into(), "1".into());
    }
    repo.sparse = vec!["a/util.py".into()];
    repo.reaches.insert("a/util.py".into(), vec!["a/test_one.py".into()]);
    repo.edit("a/util.py", "2");
    let (first, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&first), [id("a/test_one.py")], "{}", first.text());
    repo.edit("a/util.py", "3");
    let (second, _) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(ran(&second), [id("a/test_one.py")], "a result recorded at another index entry answered: {}", second.text());
}

#[test]
fn a_deleted_file_still_belongs_to_its_zone() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/old.py".into(), "1".into());
    }
    repo.edit("a/old.py", "-");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&id("top/test_all.py")), "a deletion in zone a did not reach the test above it: {}", report.text());
}

#[test]
fn the_repository_receipt_relies_on_each_zone_receipt_for_its_code_now() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("b/extra.py".into(), "1".into());
    }
    repo.prove("rit", None, false, true).1.unwrap();
    let before = repo.store.latest_receipt("zone:b", "zit").unwrap().unwrap().id();
    repo.edit("b/extra.py", "-");
    repo.prove("zit", Some("b"), false, false).1.unwrap();
    let after = repo.store.latest_receipt("zone:b", "zit").unwrap().unwrap().id();
    assert_ne!(before, after);
    repo.base.remove("b/extra.py");
    repo.states.remove("b/extra.py");
    repo.edit("a/src.py", "2");
    repo.prove("rit", None, false, false).1.unwrap();
    let root = repo.store.latest_receipt("repo", "rit").unwrap().unwrap();
    assert!(root.children.contains(&after), "the repository receipt does not rely on zone b's receipt for its code now");
    assert!(!root.children.contains(&before), "the repository receipt relies on zone b's receipt for code that is gone");
}

#[test]
fn a_runner_root_enclosing_a_narrower_zone_lists_its_tests() {
    let mut repo = Repo::new();
    repo.zones = vec![("n".into(), vec!["top/n".into()])];
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("top/n/test_n.py".into(), "1".into());
    }
    repo.declared = vec![("top/n/test_n.py".into(), "zut".into())];
    repo.outcomes.insert(id("top/n/test_n.py"), "pass".into());
    let (report, proved) = repo.prove("zut", Some("n"), false, true);
    proved.unwrap();
    assert_eq!(ran(&report), [id("top/n/test_n.py")], "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:n", "zut").unwrap().unwrap();
    assert_eq!(receipt.tests.len(), 1, "a complete receipt was written without the zone's test");
}

#[test]
fn reader_ids_of_other_nodes_are_dropped_before_anything_is_listed() {
    let mut repo = Repo::new();
    repo.reads.insert(id("b/test_b.py"), vec!["a/src.py".into()]);
    repo.prove("rit", None, false, true).1.unwrap();
    repo.listed.lock().unwrap().clear();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    let listed = repo.listed.lock().unwrap().clone();
    assert!(!listed.contains(&"py:b".to_string()), "zone b's root was listed for a reader of another node: {listed:?} {}", report.text());
    assert!(!ran(&report).contains(&id("b/test_b.py")), "{}", report.text());
}
