// codechi:test zit
mod stand_ins;

use cjin_repo::FileStates;
use cjin_store::Receipt;
use stand_ins::{id, Repo};
use std::collections::BTreeMap;

#[test]
fn stored_receipt_with_unreadable_file_moves_the_zone() {
    let mut failures = Vec::new();
    for (label, state, should_run) in [
        ("same unreadable", "unreadable:3:x", true),
        ("same readable", "1", false),
    ] {
        let mut repo = Repo::new();
        repo.cargo_roots.clear();
        for states in [&mut repo.states, &mut repo.base] {
            states.insert("a/input.txt".into(), state.into());
        }
        repo.reaches.insert("a/input.txt".into(), vec!["a/test_one.py".into(), "a/test_three.py".into()]);
        for test in [id("a/test_one.py"), id("a/test_three.py")] {
            repo.reads.insert(test, vec!["a/input.txt".into()]);
        }
        let receipt = Receipt {
            node: "zone:a".into(), level: "zut".into(),
            code: FileStates(repo.states.clone()).code_hash(&["a".into()]),
            files: repo.states.iter().filter(|(path, _)| path.starts_with("a/"))
                .map(|(path, state)| (path.clone(), state.clone())).collect(),
            outside: BTreeMap::new(), tests: vec![], children: vec![], complete: true,
        };
        repo.save_receipt_now(&receipt);
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        if result.is_err() || !report.ran.is_empty() != should_run {
            failures.push((label, format!("{result:?}"), report.text()));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn without_a_receipt_the_unreadable_base_moves_the_zone() {
    use cjin_store::Receipts;

    let mut failures = Vec::new();
    for (label, state, expected) in [
        ("same readable", "1", vec![]),
        ("same unreadable", "unreadable:3:x", vec![id("a/test_one.py"), id("a/test_three.py")]),
    ] {
        let mut repo = Repo::new();
        repo.cargo_roots.clear();
        for states in [&mut repo.states, &mut repo.base] {
            states.insert("a/input.txt".into(), state.into());
        }
        repo.reaches.insert("a/input.txt".into(), vec!["a/test_one.py".into(), "a/test_three.py".into()]);
        for test in [id("a/test_one.py"), id("a/test_three.py")] {
            repo.reads.insert(test, vec!["a/input.txt".into()]);
        }
        assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{label}");
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        let mut ran: Vec<_> = report.ran.iter().map(|run| run.case.id.clone()).collect();
        ran.sort();
        if result.is_err() || ran != expected {
            failures.push((label, expected, ran, format!("{result:?}"), report.text()));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
