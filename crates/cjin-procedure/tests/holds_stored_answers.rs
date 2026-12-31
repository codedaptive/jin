// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Observations, Receipts, Recorded, SavedRun};
use cjin_ting::TingError;
use stand_ins::{id, Repo};

#[test]
fn prove_holds_answers_from_stored_records() {
    let mut failures = Vec::new();
    for name in ["receipt answers the node", "plan over a receipt", "stored results answer tests", "listing answered from", "nothing answers from storage"] {
        let outcome = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            if name == "stored results answer tests" {
                repo.zones = vec![("c".into(), vec!["c".into()])];
                repo.roots.push("c/tests".into());
                repo.listing_rows = true;
                let tests = ["c/tests/test_c.py", "c/tests/test_d.py", "c/tests/test_e.py"];
                for states in [&mut repo.states, &mut repo.base] {
                    states.insert("c/lib.py".into(), "1".into());
                    states.extend(tests.map(|file| (file.to_string(), "1".to_string())));
                }
                for file in tests {
                    repo.declared.push((file.into(), "zut".into()));
                    repo.outcomes.insert(id(file), "pass".into());
                }
                repo.reads.insert(id(tests[0]), vec!["c/data.txt".into()]);
                repo.reaches.insert("c/lib.py".into(), tests.map(String::from).to_vec());
                repo.uncertain = vec![tests[0].into(), tests[2].into()];
                repo.budget = Some(2);
                repo.edit("c/lib.py", "2");
                let (first, result) = repo.prove("zut", Some("c"), false, false);
                result.unwrap();
                assert_eq!(first.exit, 5, "{name}: {}", first.text());
                let test_ids = [id(tests[0]), id(tests[1])];
                let observations = repo.store.observations_of(&test_ids).unwrap();
                let mut expected: Vec<String> = observations.values().flatten().map(|recorded| {
                    let Recorded::Read(observation) = recorded else { panic!("{name}: missing observations") };
                    observation.id.clone()
                }).collect();
                expected.sort();
                assert_eq!(expected.len(), 2, "{name}");
                let (report, result, holds) = repo.prove_holds("zut", Some("c"));
                result.unwrap();
                assert_eq!(report.answered.len(), 2, "{name}: {}", report.text());
                let held: Vec<_> = holds.into_iter().filter(|(results, _, _)| !results.is_empty()).collect();
                assert_eq!(held.len(), 1, "{name}");
                let (mut results, receipts, listings) = held.into_iter().next().unwrap();
                results.sort();
                assert_eq!((results, receipts, listings), (expected, vec![], vec![]), "{name}");
                return;
            }
            repo.edit("a/src.py", "2");
            repo.listing_rows = matches!(name, "listing answered from" | "plan over a receipt" | "receipt answers the node");
            if matches!(name, "plan over a receipt" | "receipt answers the node") {
                repo.cargo_roots.clear();
            }
            if name != "nothing answers from storage" {
                repo.prove("zut", Some("a"), false, false).1.unwrap();
            }
            if name == "plan over a receipt" {
                let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().id();
                let (report, result, writes) = repo.counted_prove("zut", Some("a"), true);
                result.unwrap();
                assert!(report.receipts.iter().any(|line| line.contains(&receipt[..12]) && line.contains(" holds")), "{name}: {}", report.text());
                assert!(!writes.iter().any(|write| write == "hold_answered"), "{name}: {writes:?}");
                return;
            }
            let receipt = (name == "receipt answers the node").then(|| {
                repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().id()
            });
            let listing = (name == "listing answered from").then(|| {
                let inventories = repo.store.inventories_of("py:a").unwrap();
                assert_eq!(inventories.len(), 1, "{name}");
                ("py:a".to_string(), inventories[0].key.clone())
            });
            if listing.is_some() {
                repo.edit("a/src.py", "3");
                repo.listed.lock().unwrap().clear();
            }
            let (report, result, holds) = repo.prove_holds("zut", Some("a"));
            result.unwrap();
            if let Some(receipt) = receipt {
                let held: Vec<_> = holds.into_iter().filter(|(_, receipts, _)| !receipts.is_empty()).collect();
                assert_eq!(held, vec![(vec![], vec![receipt], vec![])], "{name}: {}", report.text());
            } else if let Some(listing) = listing {
                assert!(!repo.listed.lock().unwrap().contains(&"py:a".to_string()), "{name}");
                let held: Vec<_> = holds.into_iter().filter(|(_, _, listings)| !listings.is_empty()).collect();
                assert_eq!(held, vec![(vec![], vec![], vec![listing])], "{name}: {}", report.text());
            } else {
                assert!(holds.is_empty(), "{name}: {holds:?}");
            }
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

#[test]
fn prove_holds_stored_answers_outside_judging() {
    let mut failures = Vec::new();
    for name in ["refused failure hold before listing", "ignored pass", "outside zone failure", "plan ignored pass", "plan failure"] {
        let outcome = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.listing_rows = true;
            let ignored = name.contains("ignored");
            let outside = name == "outside zone failure";
            let plan = name.starts_with("plan ");
            let test = id(if outside { "b/test_b.py" } else { "a/test_one.py" });
            if ignored {
                repo.ignored.push(test.clone());
                repo.edit("a/src.py", "2");
                repo.prove("zut", Some("a"), false, true).1.unwrap();
                repo.include_ignored = true;
            } else if outside {
                repo.cargo_roots.push("a".into());
                repo.listing_rows = false;
                let (first, result) = repo.prove("zit", Some("b"), false, true);
                result.unwrap();
                assert_eq!(first.exit, 0, "{name}: {}", first.text());
                let mut child = repo.store.latest_receipt("zone:b", "zit").unwrap().unwrap();
                child.tests.clear();
                child.children.clear();
                repo.save_receipt_now(&child);
                repo.edit("a/src.py", "2");
            } else {
                repo.edit("a/src.py", "2");
            }
            let source = if outside { "b/src.py" } else { "a/src.py" };
            let state = if outside { "1" } else { "2" };
            let mut rows = vec![Row::new(WT, source, state)];
            if outside {
                rows.push(Row::new(WT, "b/test_b.py", &repo.states["b/test_b.py"]));
            }
            let expected = repo.store.save_run(&SavedRun {
                test: &test, key: "stored", rows: &rows, duration_ms: Some(1),
                platform: "test", outcome: if ignored { "pass" } else { "fail" },
                output: "", caller: "prove", reason: None, group: None,
            }, &[]).unwrap();
            if name == "refused failure hold before listing" {
                repo.reads_window.hold_fails = Some((expected.clone(), "disk I/O error".into()));
                let (report, result) = repo.prove("zut", Some("a"), false, false);
                let text = stand_ins::failed(result);
                assert!(text.starts_with("4:store not ready, nothing run: disk I/O error"), "{name}: {text}");
                assert!(!repo.listed.lock().unwrap().contains(&"py:a".to_string()), "{name}: {}", report.text());
                assert!(report.ran.is_empty(), "{name}: {}", report.text());
                return;
            }
            let (level, zone) = if outside { ("rit", None) } else { ("zut", Some("a")) };
            if plan {
                let (report, result, writes) = repo.counted_prove(level, zone, true);
                result.unwrap();
                if !ignored {
                    assert_eq!(report.last_results.get(&test).map(String::as_str), Some("fail"), "{name}: {}", report.text());
                }
                assert!(!writes.iter().any(|write| write == "hold_answered"), "{name}: {writes:?}");
            } else {
                let (report, result, holds) = repo.prove_holds(level, zone);
                result.unwrap();
                if ignored {
                    assert!(report.ran.iter().all(|run| run.case.id != test), "{name}: {}", report.text());
                    assert!(report.answered.iter().all(|(case, _)| case.id != test), "{name}: {}", report.text());
                    assert!(!report.receipts.is_empty(), "{name}: {}", report.text());
                } else {
                    assert!(report.answered.iter().all(|(case, _)| case.id != test), "{name}: {}", report.text());
                    let root = repo.store.latest_receipt("repo", "rit").unwrap().unwrap();
                    let child = repo.store.latest_receipt("zone:b", "zit").unwrap().unwrap().id();
                    assert!(!root.children.contains(&child), "{name}: {}", report.text());
                }
                assert!(holds.iter().any(|(results, receipts, listings)| results.contains(&expected) && receipts.is_empty() && listings.is_empty()),
                    "{name}: expected {expected}, holds {holds:?}; {}", report.text());
            }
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

#[test]
fn placement_cut_holds_stored_answers() {
    let placed = id("a/test_one.py");
    let widened = id("a/test_three.py");
    let mut failures = Vec::new();
    for (name, stored) in [
        ("cut with a test left", vec![&placed]),
        ("cut with every test answered", vec![&placed, &widened]),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.outcomes.retain(|test, _| *test == placed || *test == widened);
            repo.inline.insert(widened.clone(), "a/".into());
            repo.edit("a/src.py", "2");
            let rows = [Row::new(WT, "a/src.py", "2")];
            let mut expected: Vec<String> = stored.iter().map(|test| repo.store.save_run(&SavedRun {
                test, key: "stored", rows: &rows, duration_ms: Some(1), platform: "test",
                outcome: "pass", output: "", caller: "prove", reason: None, group: None,
            }, &[]).unwrap()).collect();
            expected.sort();
            repo.placement_error = Some(stand_ins::ting_cut());
            let (report, result, holds) = repo.prove_holds("zut", Some("a"));
            result.unwrap();
            assert!(report.ran.is_empty(), "{name}: {}", report.text());
            assert_eq!(report.answered.len(), stored.len(), "{name}: {}", report.text());
            let mut held: Vec<Vec<String>> = holds.into_iter().map(|(results, _, _)| results).filter(|results| !results.is_empty()).collect();
            held.iter_mut().for_each(|results| results.sort());
            assert_eq!(held, [expected], "{name}: {}", report.text());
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

#[test]
fn failed_hold_ends_store_not_ready() {
    let placed = id("a/test_one.py");
    let widened = id("a/test_three.py");
    let other = id("b/test_b.py");
    let told_line = "Jin was told to stop; it ended 1 run and launched nothing more.";
    let told_reason = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";
    let fault = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
    let mut failures = Vec::new();
    for (name, bound, told, later_node, listing_kept, earlier) in [
        ("before the first launch", None, false, false, false, "pass"),
        ("before the first launch, in a later node", None, false, true, false, "pass"),
        ("before the first launch, after a stored failure", None, false, true, false, "fail"),
        ("at the cut", Some("the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_one, py:a/test_three.py::test_three (2); 0 test runs started."), false, false, false, "pass"),
        ("at the cut, in a later node", Some("the bound passed before the first test could be launched; tests left: py:b/test_b.py::test_b, py:a/test_three.py::test_three (2); 0 test runs started."), false, true, false, "pass"),
        ("at the cut, then told", Some("the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_one, py:a/test_three.py::test_three (2); 0 test runs started."), true, false, false, "pass"),
        ("at the cut, nothing saved", Some("the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_one (1)."), false, false, true, "pass"),
    ] {
        if told && !stand_ins::told_row_in_child("failed_hold_ends_store_not_ready", name) { continue; }
        if !told && std::env::var_os("CJIN_TOLD_ROW_CHILD").is_some() { continue; }
        let outcome = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.stop_at_placement_told = told;
            repo.cargo_roots.clear();
            repo.outcomes.retain(|test, _| [&placed, &widened, &other].contains(&test));
            repo.inline.insert(widened.clone(), "a/".into());
            let save = |repo: &Repo, test: &str, source: &str, outcome: &str| repo.store.save_run(&SavedRun {
                test, key: "stored", rows: &[Row::new(WT, source, "2")], duration_ms: Some(1), platform: "test",
                outcome, output: "", caller: "prove", reason: None, group: None,
            }, &[]).unwrap();
            repo.edit("a/src.py", "2");
            let mut refused = save(&repo, &placed, "a/src.py", earlier);
            if later_node {
                repo.edit("b/src.py", "2");
                refused = save(&repo, &other, "b/src.py", "pass");
            }
            repo.reads_window.hold_fails = Some((refused, "disk I/O error".into()));
            if listing_kept {
                repo.store.save_inventory_needing("py:a", "cached", &[Row::new(WT, "a/src.py", "2")],
                    std::slice::from_ref(&placed), &[], None, &[(placed.clone(), "a/test_one.py".into())]).unwrap();
            }
            if bound.is_some() {
                repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
            }
            if told {
                repo.placement_errors.insert("cargo".into(), TingError::Stopped(cjin_ting::StopKind::Told, "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.".into()));
            }
            let (report, result) = repo.prove("zut", (!later_node).then_some("a"), false, false);
            let text = report.text();
            assert!(repo.started_cases.lock().unwrap().is_empty(), "{name}: {text}");
            assert!(report.ran.is_empty(), "{name}: {text}");
            let answered: Vec<&String> = report.answered.iter().map(|(case, _)| &case.id).collect();
            assert_eq!(answered, if later_node { vec![&placed] } else { vec![] }, "{name}: {text}");
            let pending: Vec<&String> = report.pending.iter().map(|(case, _)| &case.id).collect();
            let left = if later_node { vec![&other, &widened] } else if listing_kept { vec![&placed] } else { vec![&placed, &widened] };
            assert_eq!(pending, left, "{name}: {text}");
            assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(),
                if listing_kept { vec!["store-not-ready", "no-progress"] } else { vec!["store-not-ready"] }, "{name}: {text}");
            if earlier == "fail" {
                assert_eq!(report.exit, 1, "{name}: {text}");
                assert!(report.stop_line.as_deref().is_some_and(|line| line.starts_with("answered fail py:a/test_one.py::test_one")), "{name}: {text}");
                assert_eq!(text.lines().last(), report.stop_line.as_deref(), "{name}: {text}");
                assert!(text.lines().any(|line| line == fault), "{name}: {text}");
            } else {
                assert_eq!(report.exit, 4, "{name}: {text}");
                assert!(report.stop_line.is_none(), "{name}: {text}");
                assert_eq!(text.lines().last(), Some(fault), "{name}: {text}");
            }
            assert!(!text.contains("store not ready, nothing run"), "{name}: {text}");
            let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
            let lines: Vec<&str> = report.shown_findings().flat_map(|named| named.lines()).collect();
            assert_eq!(lines.iter().position(|line| *line == wait), bound.map(|_| 0), "{name}: {text}");
            assert_eq!(lines.iter().position(|line| line.starts_with("the bound passed")), bound.map(|_| 1), "{name}: {text}");
            if let Some(bound) = bound {
                assert_eq!(lines[1], bound, "{name}: {text}");
            }
            assert_eq!(text.matches(&wait).count(), usize::from(bound.is_some()), "{name}: {text}");
            assert_eq!(report.shown_findings().any(|line| line == told_line), told, "{name}: {text}");
            if told {
                let reason = report.shown_findings().position(|line| line == told_reason).unwrap();
                let line = report.shown_findings().position(|line| line == told_line).unwrap();
                assert!(reason < line, "{name}: {text}");
            }
            assert_eq!(result, Err(cjin_runner::RunFault::Failed(format!("4:store not ready, nothing run: disk I/O error\n{fault}"))), "{name}: {text}");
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
