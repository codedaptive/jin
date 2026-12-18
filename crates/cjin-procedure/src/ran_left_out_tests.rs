// codechi:test zut
use crate::ran_left_out::take_left_out;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};
use cjin_rows::{Row, WT};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn excludes_the_whole_file_only_in_this_level() {
    let run = |node: &str, path: &str| Ran {
        case: TestCase {
            id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() },
        },
        outcome: "pass".into(), why_error: String::new(), seconds: 0.0, result_id: String::new(),
        output: String::new(), rows: vec![], reads: vec![Row::new(WT, path, "-")],
        compiled: BTreeSet::new(), why: vec![], duration_ms: 0,
    };
    let mut report = Report {
        ran: vec![
            run("a::old", "away"), run("mapped::one", "held"), run("b::two", "held"),
            run("a::three", "away"), run("mapped::four", "held"),
        ],
        ..Report::default()
    };
    let files = BTreeMap::from([("py:mapped::one".into(), "a".into())]);
    let taken = take_left_out(&mut report, 1, &files, &BTreeSet::from(["away".into()]));
    assert_eq!(taken, BTreeSet::from(["a".into()]));
    assert_eq!(report.left_out, vec![("py:mapped::one".into(), "away".into()), ("py:a::three".into(), "away".into())]);
    let kept: Vec<_> = report.ran.iter().map(|r| r.case.id.as_str()).collect();
    assert_eq!(kept, ["py:a::old", "py:b::two", "py:mapped::four"]);
}
