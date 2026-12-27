use super::{name_cut_stops, retain_met};
use std::collections::BTreeMap;
use crate::listing_cut::ListingCut;
use cjin_report::Report;

#[test]
fn unmet_failures_block_holds_without_counting_as_stops() {
    let mut failures = BTreeMap::from([
        ("repo".into(), vec![("py:a".into(), "a failed".into()), ("py:b".into(), "b failed".into())]),
        ("zone:b".into(), vec![("py:b".into(), "b failed".into())]),
    ]);
    let mut blocked = BTreeMap::new();
    retain_met(&mut failures, &mut blocked, &["py:a".into()]);
    assert_eq!(failures, BTreeMap::from([("repo".into(), vec![("py:a".into(), "a failed".into())])]));
    assert_eq!(blocked["zone:b"], "py:b");
    assert_eq!(blocked["repo"], "py:a");
}

#[test]
fn a_cut_names_each_root_once_in_visit_order() {
    for (visited, ending, findings, remaining) in [
        (["z", "b", "a"], Some("zone:z"), ["broken", "zone:a"], vec![]),
        (["b", "z", "a"], None, ["zone:z", "zone:a"], vec!["1:broken"]),
        (["a", "z", "b"], Some("zone:a"), ["zone:z", "broken"], vec![]),
    ] {
        for (kind, fatal_source, picked_source) in [
            ("fatal", Some("b"), None),
            ("picked", None, Some("b")),
        ] {
            let mut cut = ListingCut {
                visited: visited.map(String::from).into(), fatal_source: fatal_source.map(String::from),
                picked_source: picked_source.map(String::from),
                stops: vec!["1:broken".into()], ..ListingCut::default()
            };
            let mut report = Report::default();
            name_cut_stops(&mut cut, vec![("a", "zone:a".into()), ("z", "zone:z".into()), ("z", "repo:z".into())], &mut report);
            assert_eq!(report.stop_line.as_deref(), ending, "{kind} {visited:?}");
            assert_eq!(report.findings, findings, "{kind} {visited:?}");
            assert_eq!(cut.stops, remaining, "{kind} {visited:?}");
        }
    }
}
