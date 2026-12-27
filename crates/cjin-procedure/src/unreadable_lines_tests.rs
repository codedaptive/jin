// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_report::Ran;
use cjin_rows::{Row, CLAIM, LIST, NODE, STAT, WT};
use std::collections::BTreeSet;

macro_rules! unreadable_lines_cases {
    ($($name:ident: ($runs:expr, $test_files:expr, $before:expr, $rejected:expr, $expected:expr, $after:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let runs: Vec<Ran> = $runs.into_iter().map(|(id, rows): (&str, Vec<Row>)| Ran {
                case: TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } },
                outcome: "pass".into(), reason: None, why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows, reads: Vec::new(), compiled: BTreeSet::new(), why: Vec::new(), duration_ms: 0,
            }).collect();
            let files: BTreeSet<String> = $test_files.into_iter().map(String::from).collect();
            let mut named: BTreeSet<String> = $before.into_iter().map(String::from).collect();
            let rejected: &str = $rejected;
            let got = crate::unreadable_lines::unreadable_lines(&runs, &files, &mut named, |path| path != rejected);
            let expected: Vec<(String, String)> = $expected.into_iter().map(|(path, line): (&str, &str)| (path.into(), line.into())).collect();
            let after: BTreeSet<String> = $after.into_iter().map(String::from).collect();
            assert_eq!(got, expected);
            for (path, line) in &got {
                if files.contains(path) {
                    assert!(line.contains("the tests that depend on it: "));
                    assert!(!line.contains("cannot tell whether it changed"));
                }
            }
            assert_eq!(named, after);
        })+
    };
}

unreadable_lines_cases! {
    product_rows_are_grouped_in_path_and_test_order: (
        vec![
            ("py:z", vec![Row::new(WT, "z.txt", "unreadable:1:x"), Row::new(STAT, "a.txt", "unreadable:1:x")]),
            ("py:a", vec![Row::new(LIST, "a.txt", "unreadable:2:y"), Row::new(CLAIM, "a.txt", "unreadable:3:z")]),
        ],
        Vec::<&str>::new(), Vec::<&str>::new(), "",
        vec![
            ("a.txt", "a.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a, py:z."),
            ("z.txt", "z.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:z."),
        ],
        vec!["a.txt", "z.txt"]
    ),
    test_file_uses_the_declaration_finding: (
        vec![("py:a", vec![Row::new(WT, "test_a.py", "unreadable:3:x")])],
        vec!["test_a.py"], Vec::<&str>::new(), "",
        vec![("test_a.py", "test_a.py is unreadable (a FIFO, a socket or a device, a folder, or a file Jin may not read), so Jin cannot tell whether it declares a level, and its tests run as undeclared tests; the tests that depend on it: py:a.")],
        vec!["test_a.py"]
    ),
    already_named_paths_are_skipped: (
        vec![("py:a", vec![Row::new(WT, "a.txt", "unreadable:3:x"), Row::new(WT, "b.txt", "unreadable:3:x")])],
        Vec::<&str>::new(), vec!["a.txt"], "",
        vec![("b.txt", "b.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a.")],
        vec!["a.txt", "b.txt"]
    ),
    rejected_paths_are_skipped: (
        vec![("py:a", vec![Row::new(WT, "a.txt", "unreadable:3:x"), Row::new(WT, "b.txt", "unreadable:3:x")])],
        Vec::<&str>::new(), Vec::<&str>::new(), "a.txt",
        vec![("b.txt", "b.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a.")],
        vec!["b.txt"]
    ),
    readable_and_node_rows_are_ignored: (
        vec![("py:a", vec![Row::new(WT, "readable.txt", "abc"), Row::new(NODE, "zone:a", "unreadable:3:x")])],
        Vec::<&str>::new(), Vec::<&str>::new(), "",
        Vec::<(&str, &str)>::new(), Vec::<&str>::new()
    ),
}
