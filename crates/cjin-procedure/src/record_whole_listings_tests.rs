// codechi:test zut
use crate::cases::{FileKind, Listed};
use crate::record_whole_listings::record_whole_listings;
use cjin_cases::{TestCase, TestKind};
use cjin_discovery::Refused;
use std::collections::BTreeMap;

#[test]
fn record_whole_listings_adds_each_whole_listing_and_keeps_what_is_held() {
    let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let held = || Listed {
        case: TestCase { id: "py:a/test_a.py::t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "a/test_a.py::t".into() } },
        file: "a/test_a.py".into(), kind: FileKind::Declared, holder: None,
    };
    for (label, before, visited, failed, expected) in [
        ("a whole listing gains an empty entry", &[][..], &["py:a"][..], &[][..], vec![("py:a", 0usize)]),
        ("an entry already held keeps its tests", &["py:a"][..], &["py:a", "py:b"][..], &[][..], vec![("py:a", 1), ("py:b", 0)]),
        ("a failed listing gains no entry", &[][..], &["py:a", "py:b"][..], &["py:b"][..], vec![("py:a", 0)]),
    ] {
        let mut listed: BTreeMap<String, Vec<Listed>> = before.iter().map(|source| (source.to_string(), vec![held()])).collect();
        let refused = Refused { visited: names(visited), failed: names(failed), ..Refused::default() };
        record_whole_listings(&mut listed, &refused);
        let counts: Vec<(&str, usize)> = listed.iter().map(|(source, tests)| (source.as_str(), tests.len())).collect();
        assert_eq!(counts, expected, "{label}");
    }
}
