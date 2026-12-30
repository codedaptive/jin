// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::Inventories;
use stand_ins::{ran, Repo, BUILD_ROW};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

#[test]
fn prove_checks_build_inputs_once_per_target_and_file() {
    let mut repo = Repo::new();
    repo.roots = ["a/pkg", "a/gen", "b", "top"].map(String::from).to_vec();
    repo.outcomes.clear();
    let files: Vec<String> = (0..20).map(|i| format!("a/gen/input{i:02}.py")).collect();
    for file in &files {
        repo.states.insert(file.clone(), "1".into());
    }
    repo.states.insert("a/pkg/sub/unit.py".into(), "1".into());
    repo.states.insert("a/gen/aaa_unbuilt.py".into(), "1".into());
    repo.base = repo.states.clone();
    let tests: Vec<String> = (0..300).map(|i| format!("py:a/pkg/sub/::test_{i:03}")).collect();
    let lost = "py:a/pkg/sub/::lost";
    for test in tests.iter().map(String::as_str).chain([lost]) {
        repo.outcomes.insert(test.into(), "pass".into());
        repo.inline.insert(test.into(), "a/pkg/sub/".into());
        repo.holders.insert(test.into(), "a/test_one.py".into());
        repo.compiled.insert(test.into(), files.clone());
        repo.reads.insert(test.into(), vec![files[0].clone()]);
    }
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|error| panic!("{error:?} {}", first.text()));
    assert_eq!(ran(&first).len(), 301, "{}", first.text());
    repo.outcomes.remove(lost);
    repo.store.save_inventory_needing("py:a/pkg", "stable", &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        &tests, &[], Some(&BTreeMap::new()),
        &tests.iter().map(|test| (test.clone(), repo.inline[test].clone())).collect::<Vec<_>>()).unwrap();
    for file in &files {
        repo.edit(file, "2");
    }
    repo.edit("a/gen/aaa_unbuilt.py", "2");
    repo.build_rows = (0..2000).map(|i| Row::new(WT, format!("{BUILD_ROW}{i:04}"), "1")).collect();
    repo.builds_from_calls.store(0, Relaxed);
    repo.build_rows_checked.store(0, Relaxed);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|error| panic!("{error:?} {}", report.text()));
    let mut actual = ran(&report);
    actual.sort();
    assert_eq!(actual, tests, "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.starts_with(lost) && line.contains("dropped")), "{}", report.text());
    let calls = repo.builds_from_calls.load(Relaxed);
    assert!(calls <= 100, "builds_from calls: {calls}, bound: 100");
    let checks = repo.build_rows_checked.load(Relaxed);
    assert!(checks <= 200_000, "build rows checked: {checks}, bound: 200000");
}
