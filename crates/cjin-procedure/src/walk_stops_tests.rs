// codechi:test zut
use crate::listing_cut::ListingCut;
use crate::walk_stops::walk_stops;
use std::collections::BTreeMap;

#[test]
fn walk_stops_rows() {
    let rows = [
        (
            "unkept by name, met b first",
            vec!["zone:x"],
            vec![("zone:x", vec![("sw:a", "a"), ("sw:b", "b")])],
            vec!["sw:b", "sw:a"],
            vec![("zone:x", "sw:b", "b"), ("zone:x", "sw:a", "a")],
        ),
        (
            "shared root named once by the first node",
            vec!["zone:one", "zone:two"],
            vec![("zone:one", vec![("py:a", "w")]), ("zone:two", vec![("py:a", "w")])],
            vec!["py:a"],
            vec![("zone:one", "py:a", "w")],
        ),
        (
            "across nodes by walk",
            vec!["zone:one", "zone:two"],
            vec![("zone:one", vec![("py:z", "z")]), ("zone:two", vec![("py:a", "a")])],
            vec!["py:a", "py:z"],
            vec![("zone:two", "py:a", "a"), ("zone:one", "py:z", "z")],
        ),
        (
            "unvisited keep their order after visited",
            vec!["zone:x"],
            vec![("zone:x", vec![("py:c", "c"), ("py:b", "b"), ("py:a", "a")])],
            vec!["py:a"],
            vec![("zone:x", "py:a", "a"), ("zone:x", "py:c", "c"), ("zone:x", "py:b", "b")],
        ),
        ("node without failures", vec!["zone:none"], vec![], vec![], vec![]),
        (
            "duplicate within a node keeps the first reason",
            vec!["zone:x"],
            vec![("zone:x", vec![("py:a", "first"), ("py:a", "second")])],
            vec!["py:a"],
            vec![("zone:x", "py:a", "first")],
        ),
    ];
    let mut failed = Vec::new();
    for (name, nodes, failures, visited, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let failures: BTreeMap<String, Vec<(String, String)>> = failures.into_iter().map(|(node, sources)| {
                (node.into(), sources.into_iter().map(|(source, why)| (source.into(), why.into())).collect())
            }).collect();
            let visited: Vec<String> = visited.into_iter().map(String::from).collect();
            let expected: Vec<(String, String, String)> = expected.into_iter()
                .map(|(node, source, why)| (node.into(), source.into(), why.into())).collect();
            let cut = ListingCut { visited, ..ListingCut::default() };
            assert_eq!(walk_stops(&nodes, &failures, &cut), expected, "{name}");
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
