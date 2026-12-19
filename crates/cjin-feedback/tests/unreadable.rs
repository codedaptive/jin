// codechi:test zut
use cjin_feedback::{feedback, Looked};
use cjin_rows::{Row, OUT, WT};
macro_rules! unreadable_cases {
    ($($name:ident: ($inputs:expr, $expected:expr $(,)?)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let inputs: Vec<(&str, Vec<Row>)> = $inputs;
            let looked: Vec<_> = inputs.iter().map(|(id, rows)| Looked {
                id, package: None, rows, duration_ms: 0, why: &[], pytest: false,
            }).collect();
            let found = feedback(&looked, "ran", &Default::default(), &Default::default(), true);
            let unreadable: Vec<_> = found.iter().filter(|f| f.kind == "unreadable").collect();
            let expected: Vec<(&str, Vec<&str>)> = $expected;
            assert_eq!(unreadable.len(), expected.len());
            for (path, tests) in expected {
                let matching: Vec<_> = unreadable.iter().filter(|f| f.nature.contains(path)).collect();
                assert_eq!(matching.len(), 1, "{path}");
                assert_eq!(matching[0].kind, "unreadable");
                assert_eq!(matching[0].tests, tests, "{path}");
            }
        })+
    };
}

unreadable_cases! {
    unreadable_paths_name_each_dependent_test_once: (
        vec![
            ("z", vec![Row::new(WT, "data/x", "unreadable:12"), Row::new(OUT, "/opt/y", "unreadable:13"), Row::new(WT, "data/x", "unreadable:12")]),
            ("a", vec![Row::new(WT, "data/x", "unreadable:14")]),
        ],
        vec![("data/x", vec!["a", "z"]), ("/opt/y", vec!["z"])],
    ),
    readable_paths_produce_no_unreadable_feedback: (
        vec![("a", vec![Row::new(WT, "data/x", "blob-id"), Row::new(OUT, "/opt/y", "-")])],
        vec![],
    ),
}
