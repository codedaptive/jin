// codechi:test zit
mod stand_ins;

use stand_ins::Repo;

#[test]
fn prove_visits_changed_zone_before_other_zones_and_repository() {
    let mut repo = Repo::new();
    repo.edit("b/src.py", "2");
    let (report, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    let order: Vec<&str> = report.ran.iter().map(|run| run.case.id.as_str()).filter(|id| {
        matches!(*id, "py:b/test_b.py::test_b" | "py:a/test_one.py::test_one" | "py:top/test_all.py::test_all")
    }).collect();
    assert_eq!(order, [
        "py:b/test_b.py::test_b",
        "py:a/test_one.py::test_one",
        "py:top/test_all.py::test_all",
    ], "{}", report.text());
}

#[test]
fn prove_runs_changed_test_file_first_with_ting() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("a/test_three.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    let order: Vec<&str> = report.ran.iter().map(|run| run.case.id.as_str()).filter(|id| {
        matches!(*id, "py:a/test_one.py::test_one" | "py:a/test_three.py::test_three")
    }).collect();
    assert_eq!(order, ["py:a/test_three.py::test_three", "py:a/test_one.py::test_one"], "{}", report.text());
}
