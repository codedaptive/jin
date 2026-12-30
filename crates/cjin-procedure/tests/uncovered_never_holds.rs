// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, Repo};

fn covered_receipt(record_read: bool) -> (Repo, String) {
    let mut repo = Repo::new();
    repo.roots.retain(|root| root != "b");
    repo.roots.push("b/tests".into());
    let test = "b/tests/test_b.py";
    repo.declared.push((test.into(), "zut".into()));
    repo.states.insert(test.into(), "test-b".into());
    repo.base.insert(test.into(), "test-b".into());
    repo.blobs.insert("test-b".into(), "# codechi:test zut\npass\n".into());
    repo.outcomes.insert(id(test), "pass".into());
    if record_read {
        repo.reads.insert(id(test), vec!["b/lib.rs".into()]);
    }
    repo.edit("b/lib.rs", "2");
    repo.reaches.insert("b/lib.rs".into(), vec![test.into()]);
    let (report, result) = repo.prove("zut", Some("b"), false, true);
    result.unwrap();
    assert_eq!(report.exit, 0, "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:b", "zut").unwrap().unwrap();
    assert!(receipt.complete);
    assert!(!receipt.tests.is_empty());
    (repo, receipt.id())
}

#[test]
fn prove_says_no_hold_for_an_uncovered_node() {
    let mut failed = Vec::new();
    for (name, plan) in [("prove", false), ("plan", true)] {
        if std::panic::catch_unwind(|| {
            let (mut repo, receipt) = covered_receipt(false);
            repo.reaches.remove("b/lib.rs");
            let (report, result, writes) = repo.counted_prove("zit", Some("b"), plan);
            result.unwrap();
            if !plan {
                assert!(writes.iter().any(|write| write == "hold_answered"), "{name}: {writes:?}");
                let (_, result, holds) = repo.prove_holds("zit", Some("b"));
                result.unwrap();
                assert!(holds.iter().any(|(_, receipts, _)| receipts.contains(&receipt)), "{name}: {holds:?}");
            }
            assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{name}: {writes:?}");
            assert_eq!(repo.store.latest_receipt("zone:b", "zut").unwrap().unwrap().id(), receipt);
            assert_eq!(report.exit, 4, "{name}: {}", report.text());
            assert!(report.faults.iter().any(|f| f.reason == "no-runner" && f.paths.iter().any(|p| p == "b/lib.rs")), "{name}: {}", report.text());
            assert!(!report.receipts.iter().any(|line| line.starts_with("zone:b ") && line.contains(" holds")), "{name}: {}", report.text());
            assert_eq!(report.held, 0, "{name}: {}", report.text());
            if !plan {
                assert!(report.not_run.iter().any(|line| line.contains("zut did not hold in zone:b (a changed file in it no runner covers)")), "{name}: {}", report.text());
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn prove_says_no_hold_when_the_walk_stops_before_coverage() {
    let (mut repo, _) = covered_receipt(false);
    repo.reaches.remove("b/lib.rs");
    let store = stand_ins::counting::Counting::refusing(&repo.store);
    let (report, result) = repo.with_world(|world| {
        let world = cjin_procedure::World { store: &store, ..*world };
        let ask = cjin_procedure::Ask {
            level: "zit".into(), zone: Some("b".into()), base: "HEAD".into(), commit: "HEAD".into(), jobs: 1,
            ..Default::default()
        };
        let mut report = cjin_report::Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        (report, result)
    });
    let writes = store.into_writes();
    assert!(writes.iter().any(|write| write == "hold_answered"), "{writes:?}");
    assert!(!writes.iter().any(|write| write.starts_with("save_receipt")), "{writes:?}");
    assert!(matches!(&result, Err(cjin_runner::RunFault::Failed(error)) if error.contains("hold_answered")), "{result:?}");
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:b ") && line.contains(" holds")), "{}", report.text());
    assert_eq!(report.held, 0, "{}", report.text());
}

#[test]
fn proven_says_no_hold_for_an_uncovered_node() {
    let mut failed = Vec::new();
    for (name, covered) in [("uncovered", false), ("covered", true)] {
        if std::panic::catch_unwind(|| {
            let (mut repo, _) = covered_receipt(covered);
            if !covered {
                repo.reaches.remove("b/lib.rs");
                repo.edit("b/lib.rs", "3");
            }
            repo.ting_forbidden = true;
            let (report, result) = repo.proven("zut", Some("b"));
            result.unwrap();
            let holds = report.receipts.iter().any(|line| line.starts_with("zone:b ") && line.contains(" holds"));
            assert_eq!(holds, covered, "{name}: {}", report.text());
            assert_eq!(report.exit, if covered { 0 } else { 1 }, "{name}: {}", report.text());
            if !covered {
                assert_eq!(report.held, 0, "{name}: {}", report.text());
                assert!(report.stop_line.iter().chain(&report.findings).any(|line| line.contains("not proven: zone:b zut")), "{name}: {}", report.text());
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn proven_names_no_uncovered_file_after_a_store_cut() {
    let mut repo = Repo::new();
    repo.roots.retain(|root| root != "b");
    repo.roots.push("b/tests".into());
    repo.edit("b/lib.rs", "2");
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    let (report, result) = repo.proven("zut", None);
    let text = report.text();
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready"), "{result:?}; {text}");
    assert!(!text.contains("no runner lists tests"), "{result:?}; {text}");
    assert!(!text.contains("b/lib.rs"), "{result:?}; {text}");
}
