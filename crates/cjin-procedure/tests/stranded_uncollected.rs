// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, LIST, WT};
use cjin_store::{Inventories, Observations, Receipts, SavedRun};
use stand_ins::Repo;

#[test]
fn per_file_listing_names_stranded_tests_from_the_whole_roots_inventory() {
    let mut failed_rows = Vec::new();
    for (name, gone, inventory_source, inventory_root, expected) in [
        ("gone outside root", "src.py", "py:a", "a", true),
        ("gone inside root", "a/src.py", "py:a", "a", true),
        ("inventory belongs to another root", "src.py", "py:b", "b", false),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.default_zones.clear();
            repo.base.insert(gone.into(), "old".into());
            repo.states.remove(gone);
            repo.base.insert("a/test_broken.py".into(), "1".into());
            repo.edit("a/test_broken.py", "1");
            repo.undeclared.push("a/test_broken.py".into());
            let test = stand_ins::id("a/test_broken.py");
            let rows = [Row::new(WT, gone, "old"), Row::new(WT, "a/test_broken.py", "1")];
            let inventory_rows = [rows[0].clone(), rows[1].clone(), Row::new(LIST, inventory_root, "old")];
            repo.store.save_inventory_needing(inventory_source, "stored", &inventory_rows,
                std::slice::from_ref(&test), &[], None, &[(test.clone(), "a/test_broken.py".into())]).unwrap();
            repo.store.save_run(&SavedRun {
                test: &test, key: "stored", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass",
                output: "", caller: "prove", reason: None, group: None,
            }, &[]).unwrap();
            repo.uncollected = vec![("py:a/test_broken.py".into(), "a/test_broken.py".into(), false)];

            let (report, result) = repo.prove("zit", None, false, false);
            assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:a/test_broken.py"),
                "{name}: per-file source was not listed; {}", report.text());
            assert!(matches!(result, Err(cjin_runner::RunFault::Failed(ref text))
                if text == "1:Listing a/test_broken.py: pytest could not collect a/test_broken.py:\nImportError"),
                "{name}: {result:?}; {}", report.text());
            let stranded = format!("py:a/test_broken.py::test_broken tests {gone}, which no longer exists. Delete the test or point it at the new file.");
            assert_eq!(report.findings.iter().filter(|line| *line == &stranded).count(), usize::from(expected),
                "{name}: {}", report.text());
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}

#[test]
fn readable_uncollected_reports_stranded_tests() {
    let mut failed_rows = Vec::new();
    for (name, picked, collected, folder_reader, per_file) in [
        ("unpicked", false, false, false, false),
        ("picked", true, false, false, false),
        ("collected test read the gone file", false, true, false, false),
        ("a reader of an enclosing folder's listing", false, false, true, false),
        ("per-file listing, picked by a recorded read", false, false, false, true),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            let mut twin = Repo::new();
            for candidate in [&mut repo, &mut twin] {
                candidate.cargo_roots.clear();
                candidate.states.remove("a/src.py");
                if per_file {
                    candidate.default_zones.clear();
                } else {
                    candidate.base.remove("a/src.py");
                    candidate.edit("a/test_two.py", "2");
                }
                candidate.base.insert("a/test_broken.py".into(), "1".into());
                candidate.edit("a/test_broken.py", if picked { "2" } else { "1" });
                if picked || per_file {
                    candidate.declared.push(("a/test_broken.py".into(), "zut".into()));
                }
                let mut files = vec!["a/test_broken.py"];
                if collected {
                    files.push("a/test_one.py");
                }
                let (tests, test_files) = stand_ins::py_listing(&files);
                let rows = [Row::new(WT, "a/src.py", "old")];
                let stored_at = if per_file { "py:a/test_broken.py" } else { "py:a" };
                candidate.store.save_inventory_needing(stored_at, "stored", &rows, &tests, &[], None, &test_files).unwrap();
                let run_rows = if folder_reader { [Row::new(LIST, "a", "old")] } else { rows };
                for test in &tests {
                    candidate.store.save_run(&SavedRun {
                        test, key: "stored", rows: &run_rows, duration_ms: Some(1), platform: "test", outcome: "pass",
                        output: "", caller: "prove", reason: None, group: None,
                    }, &[]).unwrap();
                }
            }
            let source = if per_file { "py:a/test_broken.py" } else { "py:a" };
            repo.uncollected = vec![(source.into(), "a/test_broken.py".into(), false)];
            let zone = if per_file { None } else { Some("a") };
            let (report, result) = repo.prove("zit", zone, false, false);
            let (twin_report, twin_result) = twin.prove("zit", zone, false, false);
            assert!(repo.listed.lock().unwrap().iter().any(|listed| listed == source), "{name}: {source} was not listed");
            let listing = if per_file {
                "Listing a/test_broken.py: pytest could not collect a/test_broken.py:\nImportError"
            } else {
                "Listing a: pytest could not collect a/test_broken.py:\nImportError"
            };
            let stranded = "py:a/test_broken.py::test_broken tests a/src.py, which no longer exists. Delete the test or point it at the new file.";
            if picked || folder_reader || per_file {
                assert!(matches!(result, Err(cjin_runner::RunFault::Failed(ref text))
                    if text == &format!("1:{listing}")), "{name}: {result:?}; {}", report.text());
            } else {
                assert!(result.is_ok() && twin_result.is_ok(), "{name}: {result:?}; {twin_result:?}; {}", report.text());
                assert_eq!(report.exit, twin_report.exit, "{name}: {}", report.text());
                let index = report.findings.iter().position(|line| line == listing).unwrap();
                assert_eq!(report.findings.get(index + 1).map(String::as_str), Some(stranded), "{name}: {}", report.text());
            }
            assert!(report.findings.iter().any(|line| line == stranded), "{name}: {}", report.text());
            if per_file || folder_reader {
                assert!(!report.text().contains("dropped from the picks")
                    && !report.findings.iter().any(|line| line.contains("dropped from the picks")), "{name}: {}", report.text());
            }
            assert!(!report.findings.iter().any(|line| line.contains("py:a/test_one.py::test_one")
                && line.contains("which no longer exists")), "{name}: {}", report.text());
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}

#[test]
fn picked_uncollected_file_is_repicked_without_held_results() {
    let mut failed_rows = Vec::new();
    for (name, earlier_receipt) in [("earlier complete receipt", true), ("stale pass without a receipt", false)] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.default_zones.clear();
            repo.cargo_roots.clear();
            repo.base.insert("a/src.py".into(), "old".into());
            repo.edit("a/src.py", "old");
            repo.base.insert("a/test_broken.py".into(), "1".into());
            repo.edit("a/test_broken.py", "1");
            repo.declared.push(("a/test_broken.py".into(), "zut".into()));
            let test = stand_ins::id("a/test_broken.py");
            repo.outcomes.insert(test.clone(), "pass".into());

            if earlier_receipt {
                let (full, result) = repo.prove("zut", None, false, true);
                assert!(result.is_ok(), "{name}: {result:?}; {}", full.text());
                let before = repo.store.latest_receipt("repo", "zut").unwrap().unwrap();
                assert!(before.complete && before.files.get("a/src.py").is_some_and(|state| state == "old"));
                assert!(before.tests.iter().any(|held| held.test == test && held.outcome == "pass"));
            } else {
                repo.store.save_run(&SavedRun {
                    test: &test, key: "stored", rows: &[Row::new(WT, "a/src.py", "old")], duration_ms: Some(1),
                    platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
                }, &[]).unwrap();
                assert!(repo.store.latest_receipt("repo", "zut").unwrap().is_none());
            }
            repo.store.save_inventory_needing("py:a/test_broken.py", "stored", &[Row::new(WT, "a/src.py", "old")],
                std::slice::from_ref(&test), &[], None, &[(test.clone(), "a/test_broken.py".into())]).unwrap();
            repo.states.remove("a/src.py");
            repo.outcomes.remove(&test);
            repo.uncollected = vec![("py:a/test_broken.py".into(), "a/test_broken.py".into(), false)];

            let mut previous = repo.store.latest_receipt("repo", "zut").unwrap();
            for call in ["first", "second"] {
                repo.listed.lock().unwrap().clear();
                let (report, result) = repo.prove("zut", None, false, false);
                let after = repo.store.latest_receipt("repo", "zut").unwrap();
                assert!(matches!(result, Err(cjin_runner::RunFault::Failed(ref text))
                    if text == "1:Listing a/test_broken.py: pytest could not collect a/test_broken.py:\nImportError"),
                    "{name}, {call}: {result:?}; {}", report.text());
                assert!(repo.listed.lock().unwrap().iter().any(|entry| entry == "py:a/test_broken.py"),
                    "{name}, {call}: {}", report.text());
                assert!(report.findings.iter().any(|line| line == "py:a/test_broken.py::test_broken tests a/src.py, which no longer exists. Delete the test or point it at the new file."), "{name}, {call}: {}", report.text());
                assert!(!report.text().contains("dropped from the picks"), "{name}, {call}: {}", report.text());
                assert!(!report.findings.iter().any(|line| line.contains("dropped from the picks")), "{name}, {call}: {}", report.text());
                if !earlier_receipt && call == "first" {
                    assert!(after.is_some(), "{name}, {call}: no partial receipt; {}", report.text());
                }
                if after != previous {
                    let receipt = after.as_ref().unwrap();
                    assert!(!receipt.complete, "{name}, {call}: {receipt:?}");
                    assert!(!receipt.tests.iter().any(|held| held.test.starts_with("py:a/test_broken.py::")),
                        "{name}, {call}: {receipt:?}");
                }
                previous = after;
            }
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}

#[test]
fn uncollected_file_is_left_out_once_its_read_matches_base() {
    let mut failed_rows = Vec::new();
    {
        let name = "base advances after the file is repicked";
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            let mut twin = Repo::new();
            let test = stand_ins::id("a/test_broken.py");
            for candidate in [&mut repo, &mut twin] {
                candidate.cargo_roots.clear();
                candidate.base.insert("a/src.py".into(), "old".into());
                candidate.base.insert("a/test_broken.py".into(), "1".into());
                candidate.edit("a/test_broken.py", "1");
                candidate.declared.push(("a/test_broken.py".into(), "zut".into()));
                candidate.store.save_inventory_needing("py:a", "stored", &[Row::new(WT, "a/src.py", "old")],
                    std::slice::from_ref(&test), &[], None, &[(test.clone(), "a/test_broken.py".into())]).unwrap();
                candidate.store.save_run(&SavedRun {
                    test: &test, key: "stored", rows: &[Row::new(WT, "a/src.py", "old")], duration_ms: Some(1),
                    platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
                }, &[]).unwrap();
                candidate.states.remove("a/src.py");
            }
            repo.uncollected = vec![("py:a".into(), "a/test_broken.py".into(), false)];
            for call in ["first", "second"] {
                repo.listed.lock().unwrap().clear();
                let (report, result) = repo.prove("zit", Some("a"), false, false);
                assert!(matches!(result, Err(cjin_runner::RunFault::Failed(ref text))
                    if text == "1:Listing a: pytest could not collect a/test_broken.py:\nImportError"),
                    "{name}, {call}: {result:?}; {}", report.text());
                assert!(repo.listed.lock().unwrap().iter().any(|entry| entry == "py:a"),
                    "{name}, {call}: {}", report.text());
                let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
                assert!(!receipt.complete, "{name}, {call}: {receipt:?}");
                assert!(!receipt.tests.iter().any(|held| held.test.starts_with("py:a/test_broken.py::")),
                    "{name}, {call}: {receipt:?}");
            }
            for candidate in [&mut repo, &mut twin] {
                candidate.base.remove("a/src.py");
                candidate.edit("a/test_two.py", "2");
            }
            repo.listed.lock().unwrap().clear();
            let (report, result) = repo.prove("zit", Some("a"), false, false);
            let (twin_report, twin_result) = twin.prove("zit", Some("a"), false, false);
            assert!(repo.listed.lock().unwrap().iter().any(|entry| entry == "py:a"), "{name}: {}", report.text());
            assert!(result.is_ok(), "{name}: {result:?}; {}", report.text());
            assert!(twin_result.is_ok(), "{name}: {twin_result:?}; {}", twin_report.text());
            assert_eq!(report.exit, twin_report.exit, "{name}: {}; twin: {}", report.text(), twin_report.text());
            assert_eq!(report.findings.iter().filter(|line| line.as_str()
                == "Listing a: pytest could not collect a/test_broken.py:\nImportError").count(), 1,
                "{name}: {}", report.text());
            assert!(!report.ran.iter().any(|run| run.case.id.starts_with("py:a/test_broken.py::")), "{name}: {}", report.text());
            for (node, level) in [("repo", "zut"), ("repo", "zit"), ("zone:a", "zut"), ("zone:a", "zit")] {
                if let Some(receipt) = repo.store.latest_receipt(node, level).unwrap() {
                    assert!(!receipt.tests.iter().any(|held| held.test.starts_with("py:a/test_broken.py::")),
                        "{name}: {node}, {level}: {receipt:?}");
                }
            }
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}
