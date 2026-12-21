// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, Receipts, SavedRun};
use stand_ins::{id, Repo};

#[test]
fn missing_root_is_a_fault() {
    let mut repo = Repo::new();
    repo.roots.push("a/v2".into());
    repo.zones.push(("v".into(), vec!["a/v2".into()]));
    for file in ["a/v2/test_v.py", "a/v2/test_w.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), "pass".into());
        repo.sparse.push(file.into());
    }
    repo.failing.push("py:a/v2".into());
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("v"), false, true);
    assert_eq!(report.exit, 4, "{result:?} {}", report.text());
    assert!(report.faults.iter().any(|f| f.reason == "left-out" && f.slower_path.starts_with("prove in a folder that holds it")), "{}", report.text());
    assert_eq!(report.text().lines().last(), Some("tool fault: left-out; slower path: prove in a folder that holds it: py:a/v2"));
    assert!(repo.store.latest_receipt("zone:v", "zut").unwrap().is_none());
}

#[test]
fn all_picked_inputs_left_out_are_a_fault() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|name, _| name == &test);
    repo.reaches.clear();
    for file in ["a/data.py", "a/other.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    repo.sparse = vec!["a/data.py".into()];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(WT, "a/data.py", "1"), Row::new(WT, "a/other.py", "0")],
        duration_ms: 1, platform: "test", outcome: "fail", output: "failed", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(report.exit, 4, "{result:?} {}", report.text());
    assert!(report.faults.iter().any(|f| f.reason == "left-out" && f.slower_path.starts_with("prove in a folder that holds it")), "{}", report.text());
    assert_eq!(report.text().lines().last(), Some("tool fault: left-out; slower path: prove in a folder that holds it: a/data.py"));
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}
