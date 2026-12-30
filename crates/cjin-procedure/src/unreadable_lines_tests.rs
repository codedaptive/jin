// codechi:test zut
use cjin_cases::{TestCase, TestKind};
use cjin_report::Ran;
use cjin_rows::{Row, CLAIM, LIST, NODE, STAT, WT};
use std::collections::BTreeSet;

macro_rules! unreadable_lines_cases {
    ($($name:ident: ($runs:expr, $test_files:expr, $uncollected:expr, $before:expr, $rejected:expr, $expected:expr, $after:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let runs: Vec<Ran> = $runs.into_iter().map(|(id, rows): (&str, Vec<Row>)| Ran {
                case: TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } },
                outcome: "pass".into(), reason: None, why_error: String::new(), seconds: Some(0.0), result_id: String::new(),
                output: String::new(), rows, reads: Vec::new(), compiled: BTreeSet::new(), why: Vec::new(), duration_ms: Some(0), file_duration_ms: None,
                started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(), ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(),
                evidence: Default::default(), tests_left: vec![], staged_run: None,
            }).collect();
            let files: BTreeSet<String> = $test_files.into_iter().map(String::from).collect();
            let mut named: BTreeSet<String> = $before.into_iter().map(String::from).collect();
            let rejected: &str = $rejected;
            let got = crate::unreadable_lines::unreadable_lines(&runs, &files, &$uncollected, &mut named, |path| path != rejected);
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
        Vec::<&str>::new(), BTreeSet::new(), Vec::<&str>::new(), "",
        vec![
            ("a.txt", "a.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a, py:z."),
            ("z.txt", "z.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:z."),
        ],
        vec!["a.txt", "z.txt"]
    ),
    test_file_uses_the_declaration_finding: (
        vec![("py:a", vec![Row::new(WT, "test_a.py", "unreadable:3:x")])],
        vec!["test_a.py"], BTreeSet::new(), Vec::<&str>::new(), "",
        vec![("test_a.py", "test_a.py is unreadable (a FIFO, a socket or a device, or a file Jin may not read), so Jin cannot tell whether it declares a level, and its tests run as undeclared tests; the tests that depend on it: py:a.")],
        vec!["test_a.py"]
    ),
    uncollected_file_names_its_reader_instead_of_the_declaration_finding: (
        vec![("py:a", vec![Row::new(WT, "test_bad.py", "unreadable:3:x")])],
        vec!["test_bad.py"], BTreeSet::from(["test_bad.py".into()]), Vec::<&str>::new(), "",
        vec![("test_bad.py", "test_bad.py is unreadable, so its tests are unknown and none of them run; the tests that depend on it: py:a.")],
        vec!["test_bad.py"]
    ),
    uncollected_files_without_readers_are_named_once: (
        vec![], Vec::<&str>::new(), BTreeSet::from(["test_a.py".into(), "test_b.py".into(), "test_c.py".into()]),
        vec!["test_b.py"], "test_c.py",
        vec![("test_a.py", "test_a.py is unreadable, so its tests are unknown and none of them run; no test Jin knows depends on it.")],
        vec!["test_a.py", "test_b.py"]
    ),
    already_named_paths_are_skipped: (
        vec![("py:a", vec![Row::new(WT, "a.txt", "unreadable:3:x"), Row::new(WT, "b.txt", "unreadable:3:x")])],
        Vec::<&str>::new(), BTreeSet::new(), vec!["a.txt"], "",
        vec![("b.txt", "b.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a.")],
        vec!["a.txt", "b.txt"]
    ),
    rejected_paths_are_skipped: (
        vec![("py:a", vec![Row::new(WT, "a.txt", "unreadable:3:x"), Row::new(WT, "b.txt", "unreadable:3:x")])],
        Vec::<&str>::new(), BTreeSet::new(), Vec::<&str>::new(), "a.txt",
        vec![("b.txt", "b.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a.")],
        vec!["b.txt"]
    ),
    readable_and_node_rows_are_ignored: (
        vec![("py:a", vec![Row::new(WT, "readable.txt", "abc"), Row::new(NODE, "zone:a", "unreadable:3:x")])],
        Vec::<&str>::new(), BTreeSet::new(), Vec::<&str>::new(), "",
        Vec::<(&str, &str)>::new(), Vec::<&str>::new()
    ),
}
