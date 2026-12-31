// codechi:test zit
mod stand_ins;

use cjin_ting::{NotReady, TingError::NotReady as NotReadyError};
use stand_ins::{Question::Fresh, Repo};

#[test]
fn prove_orders_changed_and_shared_zones_before_repository() {
    let mut failures = Vec::new();
    for (name, edit, shared, expected) in [
        ("changed zone", "a/src.py", false, ["py:a/test_one.py::test_one", "py:b/test_b.py::test_b", "py:top/test_all.py::test_all"]),
        ("changed shared zone", "a/src.py", true, ["py:b/test_b.py::test_b", "py:a/test_one.py::test_one", "py:top/test_all.py::test_all"]),
        ("change outside zones", "Makefile", false, ["py:b/test_b.py::test_b", "py:a/test_one.py::test_one", "py:top/test_all.py::test_all"]),
    ] {
        let mut repo = Repo::new();
        repo.default_zones = ["b", "a"].map(String::from).to_vec();
        if shared { repo.shared_zones.push("a".into()); }
        repo.ting_fails = Some((Fresh, NotReadyError(NotReady::Missing)));
        repo.edit(edit, "2");
        let (report, result) = repo.prove("rit", None, false, true);
        result.unwrap();
        let order: Vec<&str> = report.ran.iter().map(|run| run.case.id.as_str()).filter(|id| {
            matches!(*id, "py:b/test_b.py::test_b" | "py:a/test_one.py::test_one" | "py:top/test_all.py::test_all")
        }).collect();
        if order != expected {
            failures.push(format!("{name}: expected {expected:?}, got {order:?}; {}", report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn prove_runs_changed_test_file_first_without_ting() {
    let mut repo = Repo::new();
    repo.ting_fails = Some((Fresh, NotReadyError(NotReady::Missing)));
    repo.edit("a/src.py", "2");
    repo.edit("a/test_three.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    let order: Vec<&str> = report.ran.iter().map(|run| run.case.id.as_str()).filter(|id| {
        matches!(*id, "py:a/test_one.py::test_one" | "py:a/test_three.py::test_three")
    }).collect();
    assert_eq!(order, ["py:a/test_three.py::test_three", "py:a/test_one.py::test_one"], "{}", report.text());
}
