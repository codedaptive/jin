// codechi:test zut
use cjin_cases::{FileRole, FileRoles, RunnerConfig};

#[test]
fn listed_test_files_get_roles() {
    use FileRole::TestFile;
    let rows = [
        ("pytest files", "pytest", vec!["r:tests/a.py::test_one", "r:tests/a.py::test_two", "r:tests/b.py::test_three"], vec![],
            vec![("tests/a.py", TestFile), ("tests/b.py", TestFile)]),
        ("swift placed and folder", "swift", vec!["r:Tests/A.swift::Suite/testOne", "r:Tests/::Suite/testTwo"], vec![],
            vec![("Tests/A.swift", TestFile), ("Tests/", TestFile)]),
        ("swift whole folder without holders", "swift", vec!["r:Tests/::Suite/testTwo"], vec![],
            vec![("Tests/", TestFile)]),
        ("swift held at one holder", "swift", vec!["r:Tests/::Suite/testTwo"],
            vec![("r:Tests/::Suite/testTwo", vec!["Tests/B.swift"])], vec![("Tests/B.swift", TestFile)]),
        ("swift with several holders", "swift", vec!["r:Tests/::Suite/testThree"],
            vec![("r:Tests/::Suite/testThree", vec!["Tests/B.swift", "Tests/C.swift"])], vec![("Tests/", TestFile)]),
        ("another runner ignored", "pytest", vec!["other:tests/other.py::test_x", "r:tests/own.py::test_y"], vec![],
            vec![("tests/own.py", TestFile)]),
        ("no tests", "pytest", vec![], vec![], vec![]),
    ];
    let mut failed = Vec::new();
    for (label, kind, tests, holders, expected) in rows {
        let runner = RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec![], program: None };
        let tests = tests.into_iter().map(String::from).collect::<Vec<_>>();
        let holders = holders.into_iter().map(|(id, files)| (id.into(), files.into_iter().map(String::from).collect())).collect();
        let expected = FileRoles(expected.into_iter().map(|(file, role)| (file.into(), role)).collect());
        let actual = crate::test_file_roles(&runner, &tests, &holders);
        if actual != expected { failed.push(format!("{label}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
