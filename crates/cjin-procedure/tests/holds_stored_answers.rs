// codechi:test zit
mod stand_ins;

use cjin_store::{Inventories, Observations, Receipts};
use stand_ins::{id, Repo};

#[test]
fn prove_holds_answers_from_stored_records() {
    let mut failures = Vec::new();
    for name in ["receipt answers the node", "stored results answer tests", "listing answered from", "nothing answers from storage"] {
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
                let mut expected: Vec<String> = observations.values().flatten().map(|observation| observation.id.clone()).collect();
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
            repo.listing_rows = name == "listing answered from";
            if name != "nothing answers from storage" {
                repo.prove("zut", Some("a"), false, false).1.unwrap();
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
