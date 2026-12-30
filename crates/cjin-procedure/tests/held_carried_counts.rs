// codechi:test zit
mod stand_ins;

use cjin_store::{Observations, Receipts, RegistrationIndex, SavedRun};
use stand_ins::{id, Repo};

#[test]
fn carried_receipt_tests_count_as_answered() {
    let mut failures = Vec::new();
    for (name, reached, edit, gone, newer, ran, answered, held, count, summary) in [
        ("all carried", false, None, false, false, vec![], vec![], 2, 2, "2 tests: 2 answered (2 by receipt), 0 ran, 0 remaining"),
        ("newer passing result carried", false, None, false, true, vec![], vec![], 2, 2, "2 tests: 2 answered (2 by receipt), 0 ran, 0 remaining"),
        ("one answered, one carried", true, None, false, false, vec![], vec![id("a/test_three.py")], 1, 2, "2 tests: 2 answered (1 by receipt), 0 ran, 0 remaining"),
        ("code changed since the receipt", true, Some("3"), false, false, vec![id("a/test_three.py")], vec![], 1, 2, "2 tests: 1 answered (1 by receipt), 1 ran, 0 remaining"),
        ("unreached result gone after code changed", true, Some("3"), true, false, vec![id("a/test_three.py")], vec![], 0, 1, "1 tests: 0 answered, 1 ran, 0 remaining"),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.outcomes.retain(|test, _| *test == id("a/test_one.py") || *test == id("a/test_three.py"));
            repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
            repo.edit("a/src.py", "2");
            if edit.is_some() {
                repo.reads.insert(id("a/test_one.py"), vec![]);
                repo.reaches.insert("a/src.py".into(), vec!["a/test_three.py".into()]);
                repo.edit("a/other.py", "2");
                repo.reaches.insert("a/other.py".into(), vec!["a/test_one.py".into()]);
            }

            let (first, result) = repo.prove("zut", Some("a"), false, false);
            result.unwrap();
            let mut first_ran: Vec<_> = first.ran.iter().map(|run| run.case.id.clone()).collect();
            first_ran.sort();
            assert_eq!(first_ran, [id("a/test_one.py"), id("a/test_three.py")], "{name}: {}", first.text());
            let previous = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            let previous_result = &previous.tests.iter().find(|test| test.test == id("a/test_one.py")).unwrap().result;
            let newer_result = if newer {
                let test = id("a/test_one.py");
                let observation = repo.store.observation_of(previous_result).unwrap().unwrap();
                let rows = repo.store.rows_of(&test, &observation.key).unwrap();
                let saved = repo.store.save_run(&SavedRun {
                    test: &test, key: &observation.key, rows: &rows, duration_ms: Some(1), platform: "test",
                    outcome: "pass", output: "newer pass", caller: "prove", reason: None, group: None,
                }, &[]).unwrap();
                assert_ne!(&saved, previous_result, "{name}");
                Some(saved)
            } else {
                None
            };
            if gone {
                assert_eq!(repo.store.clear_tests(&[id("a/test_one.py")]).unwrap(), 1, "{name}");
                assert!(repo.store.observation_of(previous_result).unwrap().is_none(), "{name}");
            }
            if reached {
                repo.reaches.insert("a/src.py".into(), vec!["a/test_three.py".into()]);
            } else {
                repo.reaches.remove("a/src.py");
            }
            if let Some(content) = edit {
                repo.reaches.remove("a/other.py");
                repo.edit("a/src.py", content);
            }

            let (report, result) = repo.prove("zut", Some("a"), false, false);
            result.unwrap();
            if edit.is_none() {
                assert!(report.findings.iter().any(|finding| finding.contains("stands only for the tests it holds")), "{name}: {}", report.text());
            }
            assert_eq!(report.ran.iter().map(|run| run.case.id.clone()).collect::<Vec<_>>(), ran, "{name}: {}", report.text());
            assert_eq!(report.answered.iter().map(|(case, _)| case.id.clone()).collect::<Vec<_>>(), answered, "{name}: {}", report.text());
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            assert_eq!(receipt.tests.len(), count, "{name}: {}", report.text());
            assert!(receipt.tests.iter().any(|test| test.test == id("a/test_three.py")), "{name}: {}", report.text());
            let carried = receipt.tests.iter().find(|test| test.test == id("a/test_one.py"));
            if gone {
                assert!(carried.is_none(), "{name}: {}", report.text());
                assert!(!receipt.complete, "{name}: {}", report.text());
            } else {
                assert_eq!(&carried.unwrap().result, newer_result.as_ref().unwrap_or(previous_result), "{name}: {}", report.text());
                if newer {
                    assert!(!receipt.complete, "{name}: {}", report.text());
                }
            }
            assert_eq!(report.held, held, "{name}: {}", report.text());
            let receipt_id = receipt.id();
            assert!(report.findings.contains(&format!("zone:a zut holds; receipt {} written ({count} tests).", &receipt_id[..12])), "{name}: {}", report.text());
            if held > 0 {
                assert_eq!(report.receipts, [format!("zone:a zut: receipt {} holds (the tests it holds, 2 tests).", &receipt_id[..12])], "{name}: {}", report.text());
            } else {
                assert!(report.receipts.is_empty(), "{name}: {}", report.text());
            }
            assert!(report.text().lines().last().unwrap().starts_with(summary), "{name}: {}", report.text());
        });
        match outcome {
            Ok(()) => eprintln!("{name}: passed"),
            Err(_) => {
                eprintln!("{name}: failed");
                failures.push(name);
            }
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
