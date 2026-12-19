// codechi:test zit
mod stand_ins;
use cjin_store::{Observations, Receipts, SavedRun};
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
                let error = proved.err().unwrap_or_default();
                assert!(error.starts_with("4:a does not compile"), "{name}: {error} {text}");
                assert!(!error.contains("no longer exists"), "{name}: {error}");
            }
            _ => {
                proved.unwrap();
            }
        }
        assert!(report.receipts.is_empty(), "{name}: {text}");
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
fn proven_reports_a_stored_failure_in_an_unlisted_unchanged_repo_test() {
    let mut repo = Repo::new();
    let test = id("top/test_all.py");
    repo.outcomes.remove(&test);
    repo.edit("a/src.py", "2");
    let (first, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    let original = std::mem::take(&mut repo.store);
    for (node, level) in [("zone:a", "zut"), ("zone:b", "zut"), ("zone:a", "zit"), ("zone:b", "zit"), ("repo", "rit")] {
        if let Some(receipt) = original.latest_receipt(node, level).unwrap() {
            repo.store.save_receipt(&receipt).unwrap();
        }
    }
    assert!(repo.store.latest_receipt("repo", "rit").unwrap().is_some());
    repo.store.save_run(&SavedRun {
        test: &test, key: "current", rows: &[], duration_ms: 1, platform: "test", outcome: "fail",
        output: "failure", caller: "prove", group: None,
    }).unwrap();
    let (report, result) = repo.proven("rit", None);
    result.unwrap();
    let text = report.text();
    assert!(report.findings.iter().any(|line| line.contains("not proven: repo rit")
        && line.contains(&test) && line.contains("has a stored fail for the code now")), "{text}");
}
