// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn a_test_whose_file_is_gone_is_neither_held_nor_answered_nor_refused() {
    let gone = id("a/test_three.py");
    for (name, after) in [("listing fails after its build", "broken"), ("listing pending", "failing"), ("listed", "")] {
        let mut repo = Repo::new();
        repo.listing_rows = true;
        repo.edit("a/test_three.py", "1");
        repo.base.insert("a/test_three.py".into(), "1".into());
        repo.edit("a/src.py", "2");
        repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
        let (first, proved) = repo.prove("zut", Some("a"), false, false);
        proved.unwrap();
        assert!(ran(&first).contains(&gone), "{name}: {}", first.text());
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("a receipt after the first proof");
        assert!(receipt.tests.iter().any(|t| t.test == gone), "{name}");

        repo.states.remove("a/test_three.py");
        repo.outcomes.remove(&gone);
        match after {
            "failing" => repo.failing = vec!["py:a".into()],
            "broken" => repo.broken = vec!["py:a".into()],
            _ => {}
        }
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        let text = report.text();
        match after {
            "broken" => {
                let error = stand_ins::failed(proved);
                assert!(error.starts_with("1:a does not compile"), "{name}: {error} {text}");
                assert!(!error.contains("no longer exists"), "{name}: {error}");
            }
            _ => {
                proved.unwrap();
            }
        }
        if after.is_empty() {
            let rewritten = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("the receipt of the second proof").id();
            assert_eq!(report.receipts, [format!("zone:a zut: receipt {} holds (the tests it holds, 1 tests).", &rewritten[..12])], "{name}: {text}");
        } else {
            assert!(report.receipts.is_empty(), "{name}: {text}");
        }
        assert!(!report.answered.iter().any(|(case, _)| case.id == gone), "{name}: {text}");
        assert!(!ran(&report).contains(&gone), "{name}: {text}");
        assert!(!report.pending.iter().any(|(case, _)| case.id == gone), "{name}: {text}");
        assert_eq!(report.refusal, None, "{name}: {text}");
        let (proven, _) = repo.proven("zut", Some("a"));
        if after.is_empty() {
            let holding = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("the receipt of the second proof");
            assert!(!holding.tests.iter().any(|t| t.test == gone), "{name}: {}", proven.text());
        } else {
            assert!(proven.receipts.is_empty(), "{name}: {}", proven.text());
        }
    }
}

#[test]
fn a_deleted_undeclared_file_is_looked_for_only_when_changed_since_the_receipt() {
    use cjin_rows::{Row, WT};
    use cjin_store::{Observations, SavedRun};

    let mut failures = Vec::new();
    for (name, deleted_before_receipt) in [("deleted in this change", false), ("deleted before receipt", true)] {
        let result = std::panic::catch_unwind(|| {
            let file = "top/test_gone.py";
            let test = "py:top/test_gone.py::test_gone";
            let mut repo = Repo::new();
            repo.states.insert(file.into(), "1".into());
            repo.base = repo.states.clone();
            repo.undeclared.push(file.into());
            repo.outcomes.insert(test.into(), "pass".into());
            let (first, proved) = repo.prove("rit", None, false, true);
            proved.unwrap_or_else(|e| panic!("{name}: {e:?} {}", first.text()));
            assert!(ran(&first).contains(&test.to_string()), "{name}: {}", first.text());
            assert!(repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().unwrap().files.contains_key(file), "{name}: {}", first.text());
            repo.store.save_run(&SavedRun {
                test, key: "failure", rows: &[Row::new(WT, file, "1")], duration_ms: Some(1), platform: "test",
                outcome: "fail", output: "", caller: "prove", group: None, reason: None,
            }, &[]).unwrap();
            repo.states.remove(file);
            repo.outcomes.remove(test);
            if deleted_before_receipt {
                let (deletion, proved) = repo.prove("rit", None, false, false);
                proved.unwrap_or_else(|e| panic!("{name}: {e:?} {}", deletion.text()));
                let receipt = repo.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().unwrap();
                assert!(!receipt.files.contains_key(file), "{name}: {}", deletion.text());
                repo.edit("Makefile", "2");
            }
            let before = repo.store.observations_of(&[test.to_string()]).unwrap().values().map(Vec::len).sum::<usize>();
            let (report, proved) = repo.prove("rit", None, false, false);
            let text = report.text();
            proved.unwrap_or_else(|e| panic!("{name}: {e:?} {text}"));
            let named: Vec<_> = report.findings.iter().filter(|line| line.starts_with(test)).collect();
            assert_eq!(named.len(), if deleted_before_receipt { 0 } else { 1 }, "{name}: {text}");
            if !deleted_before_receipt {
                assert!(named[0].contains("its file top/test_gone.py is not in this tree")
                    && named[0].contains("dropped") && named[0].ends_with("nothing runs in its place."), "{name}: {text}");
            }
            assert!(!ran(&report).contains(&test.to_string()), "{name}: {text}");
            let after = repo.store.observations_of(&[test.to_string()]).unwrap().values().map(Vec::len).sum::<usize>();
            assert_eq!(after, before, "{name}: {text}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
