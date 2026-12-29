// codechi:test zit
mod stand_ins;
use cjin_repo::FileStates;
use cjin_store::{History, Inventories, Receipts};
use stand_ins::Repo;

#[test]
fn old_top_source_does_not_answer_a_fresh_listing() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.store.save_inventory_needing(
        "py:", "old", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")],
        &["py:a/test_one.py::test_one".into()], &[], None,
    ).unwrap();

    let (report, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:."), "{}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == "py:top/test_all.py::test_all"), "{}", report.text());
    let written = repo.store.inventories_of("py:.").unwrap();
    assert!(written.iter().any(|inventory| inventory.tests.iter().any(|test| test == "py:top/test_all.py::test_all")));
    let old = repo.store.inventories_of("py:").unwrap();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].key, "old");
    assert_eq!(old[0].rows, [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")]);
    assert_eq!(old[0].tests, ["py:a/test_one.py::test_one"]);
    assert!(old[0].ignored.is_empty());
    assert!(old[0].needs_features.is_none());
}

#[test]
fn skipped_listing_uses_this_calls_answer_and_preserves_the_older_failure() {
    let mut failures = Vec::new();
    for (name, source) in [("tracer fault", "py:a"), ("tool fault", "py:a"), ("swift failed", "sw:a")] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            repo.edit("a/src.py", "2");
            if source == "sw:a" {
                repo.swift_roots = vec!["a".into()];
                for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
                    for map in [&mut repo.states, &mut repo.base] {
                        map.insert(file.into(), "1".into());
                    }
                }
                repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
                let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
                repo.outcomes.insert(test.clone(), "pass".into());
                repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
                repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
                repo.edit("a/Tests/ShopTests/CartTests.swift", "2");
                repo.failing.push(source.into());
            } else if name == "tool fault" {
                repo.faulting.push(source.into());
            } else {
                repo.untraced_once.push(source.into());
            }
            cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), source, Some("cannot list a")).unwrap();
            let notes = repo.store.findings().unwrap();
            let (report, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            let after = repo.store.findings().unwrap();
            repo.edit("Makefile", "2");
            let (later, result) = repo.prove("zut", Some("a"), true, true);
            result.unwrap();
            let finding = format!("the last listing of {source} failed");
            assert!(later.findings.iter().any(|line| line.contains(&finding)), "{name}: {}", later.text());
            assert_eq!(after.iter().filter(|(kind, note)| kind == cjin_procedure::LISTING && note.starts_with(&format!("{source}\t"))).collect::<Vec<_>>(),
                notes.iter().filter(|(kind, note)| kind == cjin_procedure::LISTING && note.starts_with(&format!("{source}\t"))).collect::<Vec<_>>(), "{name}");
            assert!(!report.findings.iter().any(|line| line.contains(&finding)), "{name}: {}", report.text());
            assert!(repo.listed.lock().unwrap().iter().any(|listed| listed == source), "{name}: {}", report.text());
            match name {
                "tracer fault" => assert!(report.ran.iter().any(|run| run.case.id == "py:a/test_one.py::test_one"), "{name}: {}", report.text()),
                "tool fault" => assert!(report.text().contains("listing-timeout"), "{name}: {}", report.text()),
                _ => assert!(report.text().contains("a cannot be listed"), "{name}: {}", report.text()),
            }
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn tracer_fault_before_a_stop_does_not_reuse_an_older_failure() {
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
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("cannot list a")).unwrap();
    repo.untraced_once.push("py:a".into());
    repo.stopping.push("py:b".into());

    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    let listed = repo.listed.lock().unwrap();
    let a = listed.iter().position(|source| source == "py:a").unwrap();
    let b = listed.iter().position(|source| source == "py:b").unwrap();
    assert!(a < b, "{listed:?}: {}", report.text());
    assert!(report.text().contains("stopped"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("the last listing of py:a failed")), "{}", report.text());
    assert!(!report.not_run.iter().any(|line| line.contains("zone:a") && line.contains("listing of py:a failed")), "{}", report.text());
    assert!(report.receipts.iter().any(|line| line.starts_with("zone:a zut:") && line.contains(" holds")), "{}", report.text());
}

#[test]
fn failed_untraced_listings_are_not_kept() {
    let mut failures = Vec::new();
    for (name, source) in [("swift failed", "sw:a"), ("tracer fault", "py:a")] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            if source == "sw:a" {
                repo.swift_roots = vec!["a".into()];
                for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
                    for map in [&mut repo.states, &mut repo.base] {
                        map.insert(file.into(), "1".into());
                    }
                }
                repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
                let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
                repo.outcomes.insert(test.clone(), "pass".into());
                repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
                repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
                repo.failing.push(source.into());
                repo.edit("a/Tests/ShopTests/CartTests.swift", "2");
            } else {
                repo.untraced_once.push(source.into());
                repo.edit("a/src.py", "2");
            }
            let (proof, _) = repo.prove("zut", Some("a"), false, source == "sw:a");
            assert!(repo.listed.lock().unwrap().iter().any(|listed| listed == source),
                "{name}: {source} was not listed in the proof: {}", proof.text());
            let (plan, _) = repo.prove("zut", Some("a"), true, source == "sw:a");
            let forbidden = format!("the last listing of {source} failed");
            assert!(!plan.findings.iter().any(|finding| finding.contains(&forbidden)),
                "{name}: plan retained {forbidden}: {}", plan.text());
            let notes = repo.store.findings().unwrap();
            assert!(!notes.iter().any(|(kind, note)| kind == cjin_procedure::LISTING && note.starts_with(&format!("{source}\t"))),
                "{name}: a listing note for {source} was kept: {notes:?}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
