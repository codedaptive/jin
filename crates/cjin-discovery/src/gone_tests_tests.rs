use super::gone_tests;
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, WT};
use cjin_store::StoredInventory;

#[test]
fn gone_tests_are_those_whose_own_read_file_is_absent_now() {
    let config = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None };
    let runner = runner_fake::Fake::default();
    let inventory = |rows: Vec<Row>, tests: &[&str]| StoredInventory {
        key: "k".into(), rows, tests: tests.iter().map(|t| t.to_string()).collect(), ignored: Vec::new(), needs_features: None, failure: None,
        test_files: tests.iter().map(|id| (id.to_string(), "p/test_a.py".into())).collect(),
    };
    for (name, rows, now, expected) in [
        ("own file deleted", vec![Row::new(WT, "p/test_a.py", "1")], "-", vec!["py:p/test_a.py::t"]),
        ("own file present", vec![Row::new(WT, "p/test_a.py", "1")], "2", vec![]),
        ("only a read source deleted", vec![Row::new(WT, "p/src.py", "1")], "-", vec![]),
        ("never seen present", vec![Row::new(WT, "p/test_a.py", "-")], "-", vec![]),
    ] {
        let stored = [inventory(rows, &["py:p/test_a.py::t", "other:p/test_a.py::t"])];
        let gone = gone_tests(&runner, &config, &stored, &|_| {
            if crate::in_look() { now.to_string() } else { "asked outside the look".to_string() }
        }).unwrap();
        assert_eq!(gone.iter().map(String::as_str).collect::<Vec<_>>(), expected, "{name}");
    }
}
