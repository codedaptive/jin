// codechi:test zit
mod stand_ins;

use cjin_repo::FileStates;
use cjin_store::{History, Inventories, Receipts};
use stand_ins::Repo;

fn kept_failure(repo: &Repo, source: &str, why: &str) {
    let root = source.split_once(':').unwrap().1;
    let file = format!("{root}/src.py");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, &file, &repo.states[&file])];
    repo.store.save_failed_inventory(source, "failure", &rows, why).unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), source, Some(why)).unwrap();
}

#[test]
fn an_unlistable_root_leaves_its_node_without_a_receipt() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.seen_failing = repo.roots.iter().map(|root| format!("py:{root}")).collect();
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    assert!(stand_ins::failed(result).starts_with("1:a does not compile"), "{}", initial.text());
    repo.failing = std::mem::take(&mut repo.seen_failing);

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
    assert_eq!(stand_ins::failed(result), "1:a does not compile");
    let (again, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(stand_ins::failed(result), "1:a does not compile");
    assert_eq!(report.exit, 1, "{}; writes: {writes:?}", report.text());
    assert!(report.total_unknown, "{}", report.text());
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

    kept_failure(&repo, "py:a", "a cannot be listed");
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
fn an_uncut_walk_names_a_shared_failed_root_once_on_the_repository_and_its_zone_parts_hold() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.default_zones.clear();
    repo.zones = vec![
        ("one".into(), vec!["a/one".into()]),
        ("two".into(), vec!["a/two".into()]),
    ];
    repo.edit("a/one/src.py", "1");
    repo.edit("a/two/src.py", "1");
    let (initial, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());

    kept_failure(&repo, "py:a", "a cannot be listed");
    let (report, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    let reasons: Vec<_> = report.stop_line.iter().chain(&report.findings)
        .filter(|line| line.contains("the last listing of py:a failed for the files it holds now ("))
        .collect();
    assert_eq!(reasons.len(), 1, "{}", report.text());
    assert!(reasons[0].starts_with("repo:"), "{}", report.text());
    assert_eq!(reasons[0].matches("a cannot be listed").count(), 1, "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    for id in ["zone:one", "zone:two"] {
        assert!(report.receipts.iter().any(|line| line.contains(&format!("{id} zut")) && line.contains("holds")), "{}", report.text());
        assert!(!report.not_run.iter().any(|line| line.contains(&format!("did not hold in {id}"))), "{}", report.text());
    }
}

#[test]
fn a_plan_does_not_report_a_hold_over_a_standing_failed_listing() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    kept_failure(&repo, "py:a", "a cannot be listed");

    let (report, result) = repo.prove("zit", Some("a"), true, false);
    result.unwrap();
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a ") && line.contains(" holds")), "{}", report.text());
    assert_eq!(report.held, 0, "{}", report.text());
}

#[test]
fn a_stopped_walk_does_not_report_a_hold_over_a_standing_failed_listing() {
    if !stand_ins::told_row_in_child("a_stopped_walk_does_not_report_a_hold_over_a_standing_failed_listing", "only") { return; }
    let mut repo = Repo::new();
    repo.stop_on_listing = true;
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    repo.listed.lock().unwrap().clear();
    repo.edit("b/src.py", "2");
    repo.edit("a/src.py", "1");
    kept_failure(&repo, "py:a", "a cannot be listed");
    repo.edit("a/src.py", "2");
    repo.failing = vec!["py:a".into()];
    repo.stopping.push("py:b".into());

    let (report, proved, result) = repo.prove_carried("rit", None, false, false);
    result.unwrap();
    let listed = repo.listed.lock().unwrap().clone();
    let at = |root: &str| listed.iter().position(|source| source == root);
    assert!(at("py:a").is_some_and(|a| at("py:b").is_some_and(|b| a < b)), "{listed:?}: {}", report.text());
    let prefix = format!("py:a\t{}\t", FileStates(repo.states.clone()).code_hash(&["a".into()]));
    let notes = repo.store.findings().unwrap();
    assert!(notes.iter().any(|(kind, message)| kind == "listing"
        && message.strip_prefix(&prefix).is_some_and(|why| !why.is_empty())), "{notes:?}");
    assert!(report.text().contains("stopped"), "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a ") && line.contains(" holds")), "{}", report.text());
    assert_eq!(report.held, 0, "{}", report.text());
    assert_eq!(proved.launched, 0, "{}", report.text());
    assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Listing, cjin_report::StopKind::Told]), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.findings.iter().any(|f| f == "py:a: a cannot be listed"), "{}", report.text());
    let text = report.text();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.last().copied(), Some("zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (py:a: a cannot be listed). Fix what stopped it, then prove."), "{text}");
    assert!(lines.iter().position(|line| line.contains("Jin was told to stop; ")).is_some_and(|index| index < lines.len() - 1), "{text}");
}

#[test]
fn a_bounded_walk_does_not_report_a_hold_over_a_standing_failed_listing() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    repo.listed.lock().unwrap().clear();
    repo.edit("b/src.py", "2");
    repo.edit("a/src.py", "1");
    kept_failure(&repo, "py:a", "a cannot be listed");
    repo.edit("a/src.py", "2");
    repo.failing = vec!["py:a".into()];
    repo.bounded_listings.push("py:b".into());

    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    let listed = repo.listed.lock().unwrap().clone();
    let at = |root: &str| listed.iter().position(|source| source == root);
    assert!(at("py:a").is_some_and(|a| at("py:b").is_some_and(|b| a < b)), "{listed:?}: {}", report.text());
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a ") && line.contains(" holds")), "{}", report.text());
    assert_eq!(report.held, 0, "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Listing]), "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    let text = report.text();
    assert!(!text.contains("test runs started, and neither a finished test nor the whole listing of a root was saved."), "{text}");
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.last().copied(), Some("zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (py:a: a cannot be listed). Fix what stopped it, then prove."), "{text}");
    let bound = report.shown_findings().find(|line| line.starts_with("the bound passed")).unwrap_or_else(|| panic!("{text}"));
    assert!(bound.contains("roots not listed: py:b"), "{text}");
    assert!(lines.iter().position(|line| line.contains(bound.as_str())).is_some_and(|index| index < lines.len() - 1), "{text}");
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
        assert_eq!(report.exit == 5, stopped, "stopped={stopped}: {}", report.text());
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

#[test]
fn a_fatal_fault_listing_still_runs_the_listed_roots() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.broken.push("4:py:a".into());
    repo.edit("a/src.py", "2");
    repo.edit("b/test_b.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b"), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{}", report.text());
    assert!(report.refusal.as_deref().is_some_and(|refusal| refusal.contains("listing-timeout")), "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    let notes = repo.store.findings().unwrap();
    assert!(notes.iter().any(|(kind, message)| {
        let fields: Vec<_> = message.split('\t').collect();
        kind == "listing" && fields.len() == 3 && fields[0] == "py:a" && fields[1] == cjin_rows::NO_READS
            && fields[2].contains("listing-timeout")
    }), "{notes:?}");
}

#[test]
fn a_failed_swift_root_still_runs_the_listed_roots() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["b".into()];
    repo.swift_roots = vec!["a".into()];
    repo.failing.push("sw:a/".into());
    for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
    repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
    repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
    repo.reaches.insert("a/Sources/Cart.swift".into(), vec!["a/Tests/ShopTests/CartTests.swift".into()]);
    repo.edit("a/Sources/Cart.swift", "2");
    repo.edit("b/test_b.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b"), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.stop_line.as_deref().is_some_and(|line| line.contains("the last listing of sw:a") && line.contains("failed for the files it holds now")),"{}", report.text());
    assert!(repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().is_none(), "{}", report.text());
}

#[test]
fn a_failed_swift_build_still_runs_the_listed_roots() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["b".into()];
    repo.swift_roots = vec!["a".into()];
    repo.broken.push("1:sw:a/".into());
    for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
    repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
    repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
    repo.reaches.insert("a/Sources/Cart.swift".into(), vec!["a/Tests/ShopTests/CartTests.swift".into()]);
    repo.edit("a/Sources/Cart.swift", "2");
    repo.edit("b/test_b.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b"), "{}", report.text());
    let error = stand_ins::failed(result);
    assert!(error.starts_with("1:a/") && error.ends_with(" does not compile"), "{error}; {}", report.text());
    assert!(repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().is_none(), "{}", report.text());
}

#[test]
fn a_build_failure_after_a_tool_fault_still_ends_the_call() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.broken.push("4:py:a".into());
    repo.broken.push("1:py:b".into());
    repo.placement_error = Some(cjin_ting::TingError::NotReady(cjin_ting::NotReady::Incomplete("partial".into())));
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    let error = stand_ins::failed(result);
    assert!(error.starts_with("1:") && error.contains("Ting not ready")
        && error.lines().last() == Some("b does not compile"), "{error}; {}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{}", report.text());
}

#[test]
fn a_carried_build_failure_outranks_a_later_placement_error() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.broken.push("1:py:a".into());
    repo.placement_error = Some(cjin_ting::TingError::NotReady(cjin_ting::NotReady::Incomplete("partial".into())));
    repo.edit("a/src.py", "2");
    repo.edit("b/test_b.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:a"), "{}", report.text());
    let error = stand_ins::failed(result);
    assert!(error.starts_with("1:") && error.contains("Ting not ready")
        && error.lines().last() == Some("a does not compile"), "{error}; {}", report.text());
}

#[test]
fn a_gone_test_under_a_failed_build_still_runs_the_listed_roots() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.broken.push("1:py:a".into());
    let test = stand_ins::id("a/test_old.py");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "1")];
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "old", &rows,
        std::slice::from_ref(&test), &[], None, &[(test.clone(), "a/test_old.py".into())]).unwrap();
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &test, key: "old", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None, reason: None,
    }, &[]).unwrap();
    repo.edit("a/src.py", "2");
    repo.edit("b/test_b.py", "2");
    let (report, result) = repo.prove("rit", None, false, false);
    assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b"), "{}", report.text());
    let error = stand_ins::failed(result);
    assert!(error.starts_with("1:py:a/test_old.py::test_old tests a/test_old.py, which no longer exists."), "{error}");
}

macro_rules! cut_walk_keeps_kept_failed_listing {
    ($($name:ident: $told:expr, $cut:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["0".into(), "a".into()];
            repo.edit("a/src.py", "2");
            let (initial, result) = repo.prove("zit", Some("a"), false, true);
            result.unwrap();
            assert_eq!(initial.exit, 0, "{}", initial.text());
            let id = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("zone:a zut receipt").id();
            repo.edit("0/src.py", "3");
            kept_failure(&repo, "py:a", "a cannot be listed");
            repo.listed.lock().unwrap().clear();
            if $told {
                repo.stopping.push("py:0".into());
            } else {
                repo.bounded_listings.push("py:0".into());
            }

            let (report, result) = repo.prove("rit", None, false, true);
            result.unwrap();
            let listed = repo.listed.lock().unwrap().clone();
            assert_eq!(listed.first().map(String::as_str), Some("py:0"), "{}", report.text());
            assert!(!listed.iter().any(|source| source.starts_with("py:a")), "{listed:?}: {}", report.text());
            assert!(report.text().lines().any(|line| line.contains($cut)), "{}", report.text());
            let notes = repo.store.findings().unwrap();
            let last = notes.iter().rev().find(|(kind, message)| kind == "listing" && message.starts_with("py:a\t"));
            assert_eq!(last.and_then(|(_, message)| message.split('\t').nth(2)), Some("a cannot be listed"), "{notes:?}");

            repo.stopping.clear();
            repo.bounded_listings.clear();
            let (report, result, writes) = repo.counted_prove("zit", Some("a"), false);
            result.unwrap();
            assert_eq!(report.exit, 1, "{}", report.text());
            assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{writes:?}");
            assert!(report.not_run.iter().any(|line| line.contains("zut did not hold in zone:a (the listing of py:a failed)")), "{}", report.text());
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().id(), id);
        })+
    };
}

cut_walk_keeps_kept_failed_listing! {
    told_cut_before_kept_failed_listing_keeps_it: true, "Jin was told to stop",
    bound_cut_before_kept_failed_listing_keeps_it: false, "roots not listed: py:0, py:a",
}

#[test]
fn an_uncut_walk_names_each_stop_and_ends_on_the_first_met() {
    let mut failed_rows = Vec::new();
    for (name, fatal_root, file, fatal_first) in [
        ("fatal first", "a", "b/test_broken.py", true),
        ("uncollected first", "b", "a/test_broken.py", false),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into(), "b".into()];
            repo.base.insert(file.into(), "1".into());
            repo.edit(file, "1");
            repo.declared.push((file.into(), "zut".into()));
            let test = stand_ins::id(file);
            repo.outcomes.insert(test.clone(), "pass".into());
            let before = if fatal_first {
                let (report, result) = repo.prove("zut", Some("b"), false, true);
                assert!(result.is_ok(), "{name}: {result:?}; {}", report.text());
                assert_eq!(report.exit, 0, "{name}: {}", report.text());
                let receipt = repo.store.latest_receipt("zone:b", "zut").unwrap().unwrap();
                assert!(receipt.tests.iter().any(|held| held.test == test && held.outcome == "pass"),
                    "{name}: {receipt:?}");
                Some(receipt)
            } else {
                None
            };
            repo.listed.lock().unwrap().clear();
            repo.edit(file, "2");
            let source = format!("py:{fatal_root}");
            kept_failure(&repo, &source, "cannot be listed");
            repo.edit(&format!("{fatal_root}/src.py"), "2");
            repo.broken.push(format!("1:{source}"));
            let uncollected_root = if fatal_first { "b" } else { "a" };
            repo.uncollected = vec![(format!("py:{uncollected_root}"), file.into(), false)];

            let (report, result) = repo.prove("rit", None, false, false);
            let error = stand_ins::failed(result);
            let listed = repo.listed.lock().unwrap();
            let at = |root: &str| listed.iter().position(|source| source == root);
            assert!(at("py:a").is_some_and(|a| at("py:b").is_some_and(|b| a < b)),
                "{name}: {listed:?}; {}", report.text());
            if fatal_first {
                assert!(error.starts_with("1:a does not compile"), "{name}: {error}; {}", report.text());
                assert!(!error.contains(file), "{name}: {error}; {}", report.text());
                assert!(report.findings.iter().any(|line| line.contains(file)), "{name}: {}", report.text());
                let after = repo.store.latest_receipt("zone:b", "zut").unwrap();
                assert!(after.is_some(), "{name}: missing receipt");
                assert_ne!(after, before, "{name}: receipt was not updated");
                let receipt = after.as_ref().unwrap();
                assert!(!receipt.complete, "{name}: {receipt:?}");
                assert!(!receipt.tests.iter().any(|held| held.test == test), "{name}: {receipt:?}");
            } else {
                assert!(error.starts_with("1:") && error.contains(file), "{name}: {error}; {}", report.text());
                assert!(!error.contains("b does not compile"), "{name}: {error}; {}", report.text());
                assert!(report.findings.iter().any(|line| line.contains("b does not compile")),
                    "{name}: {}", report.text());
            }
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}

#[test]
fn a_cut_walk_ends_on_a_picked_file_met_before_a_fatal_root() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into(), "c".into()];
    repo.default_zones.push("c".into());
    let file = "a/test_broken.py";
    repo.base.insert(file.into(), "1".into());
    repo.edit(file, "1");
    repo.declared.push((file.into(), "zut".into()));
    repo.outcomes.insert(stand_ins::id(file), "pass".into());
    repo.listed.lock().unwrap().clear();
    repo.edit(file, "2");
    kept_failure(&repo, "py:b", "cannot be listed");
    repo.edit("b/src.py", "2");
    repo.edit("c/src.py", "2");
    repo.broken.push("1:py:b".into());
    repo.uncollected = vec![("py:a".into(), file.into(), false)];
    repo.bounded_listings.push("py:c".into());

    let (report, result) = repo.prove("rit", None, false, false);
    let text = report.text();
    let listed = repo.listed.lock().unwrap();
    let at = |root: &str| listed.iter().position(|source| source == root);
    assert!(at("py:a").is_some_and(|a| at("py:b").is_some_and(|b|
        at("py:c").is_some_and(|c| a < b && b < c))), "{listed:?}; {text}");
    assert_eq!(report.exit, 1, "{text}");
    assert_eq!(report.stop_line.as_deref(), Some("ImportError"), "{result:?}; {text}");
    let collect = format!("Listing a: pytest could not collect {file}:");
    assert_eq!(report.shown_findings().last(), Some(&collect), "{text}");
    assert!(report.shown_findings().any(|line| line.contains("b does not compile")), "{text}");
    assert!(report.shown_findings().any(|line| line.starts_with("the bound passed")), "{text}");
    let uncollected = text.rfind(&format!("could not collect {file}")).unwrap_or_else(|| panic!("{text}"));
    let fatal = text.find("b does not compile").unwrap_or_else(|| panic!("{text}"));
    let bound = text.find("the bound passed").unwrap_or_else(|| panic!("{text}"));
    assert!(fatal < uncollected && bound < uncollected, "{text}");
    let tail = &text[uncollected..];
    assert!(!tail.contains("b does not compile") && !tail.contains("the bound passed"), "{text}");
    assert_eq!(text.lines().last(), Some("ImportError"), "{text}");
}
