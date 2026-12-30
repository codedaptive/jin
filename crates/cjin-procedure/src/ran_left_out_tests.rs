// codechi:test zut
use crate::ran_left_out::ran_left_out;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

macro_rules! left_out_rows {
    ($($name:ident: ($read:expr, $named:expr, $taken:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let case = |node: &str| TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() } };
            let files = BTreeMap::from([("py:mapped::one".into(), "a".into())]);
            let met = Instant::now();
            let rows: Vec<(&str, &str, u64)> = $read;
            let mut read: Vec<_> = rows.into_iter().map(|(node, path, seconds)|
                (case(node), path.to_string(), met + std::time::Duration::from_secs(seconds))).collect();
            let mut report = Report::default();
            let got = ran_left_out(&mut report, &mut read, &files);
            let named: Vec<(&str, &str)> = $named;
            assert_eq!(report.left_out, named.into_iter().map(|(test, path)| (test.to_string(), path.to_string())).collect::<Vec<_>>());
            let taken: Vec<&str> = $taken;
            assert_eq!(got, taken.into_iter().map(String::from).collect::<BTreeSet<_>>());
            assert!(report.ran.is_empty());
        })+
    };
}

left_out_rows! {
    nothing_read: (vec![], vec![], vec![]),
    mapped_file: (
        vec![("mapped::one", "away", 0), ("b::two", "away", 0)],
        vec![("py:mapped::one", "away"), ("py:b::two", "away")], vec!["a", "b"]
    ),
    distinct_paths: (
        vec![("b::two", "gone/x", 0), ("c::three", "gone/y", 0)],
        vec![("py:b::two", "gone/x"), ("py:c::three", "gone/y")], vec!["b", "c"]
    ),
    met_order_with_stable_ties: (
        vec![("d::four", "last", 2), ("b::two", "first", 0), ("c::three", "tied", 0), ("mapped::one", "middle", 1)],
        vec![("py:b::two", "first"), ("py:c::three", "tied"), ("py:mapped::one", "middle"), ("py:d::four", "last")],
        vec!["a", "b", "c", "d"]
    ),
}

#[test]
fn met_order_preserves_large_interleaved_ties() {
    let met = Instant::now();
    let mut read: Vec<_> = (0..64).rev().map(|n| {
        let node = format!("z{n:02}::test");
        let case = TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } };
        (case, "outside".to_string(), met + std::time::Duration::from_secs(n % 2))
    }).collect();
    let mut report = Report::default();
    ran_left_out(&mut report, &mut read, &BTreeMap::new());
    let expected: Vec<_> = (0..32).rev().map(|n| (format!("py:z{:02}::test", 2 * n), "outside".to_string()))
        .chain((0..32).rev().map(|n| (format!("py:z{:02}::test", 2 * n + 1), "outside".to_string())))
        .collect();
    assert_eq!(report.left_out, expected);
}
