// codechi:test zut
use crate::Launch;
use cjin_cases::{TestCase, TestKind};

fn case(file: &str, i: usize) -> (TestCase, Vec<String>) {
    let node = format!("{file}::test_{i}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

#[test]
fn file_runs_are_the_runs_launch_makes_in_the_given_order() {
    let cases = [case("a.py", 0), case("a.py", 1), case("b.py", 0), case("a.py", 2)];
    for (per_case, expected) in [
        (None, vec![vec!["p:a.py::test_0", "p:a.py::test_1"], vec!["p:b.py::test_0"], vec!["p:a.py::test_2"]]),
        (Some("a.py"), vec![vec!["p:a.py::test_0"], vec!["p:a.py::test_1"], vec!["p:b.py::test_0"], vec!["p:a.py::test_2"]]),
    ] {
        let mut launch = Launch { files: cases.iter().map(|(case, _)| (case.id.clone(), case.file())).collect(), ..Launch::default() };
        launch.per_case.extend(per_case.map(String::from));
        let runs: Vec<Vec<&str>> = launch.file_runs(&cases).iter()
            .map(|run| run.iter().map(|case| case.id.as_str()).collect()).collect();
        assert_eq!(runs, expected, "per_case={per_case:?}");
    }
}
