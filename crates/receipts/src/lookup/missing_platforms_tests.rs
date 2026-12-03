use std::collections::BTreeMap;

use crate::receipt::Verdict;

use super::{fixture_stored, missing_platforms};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn missing_platforms_lists_named_platforms_without_an_answer() {
    let rows = [
        ("none named", vec![], vec![("a1", LINUX, Verdict::Broken)], vec![]),
        ("a named platform with no newest", vec![MAC], vec![("a1", LINUX, Verdict::Proven)], vec![MAC]),
        ("a named platform whose newest is broken", vec![LINUX], vec![("a1", LINUX, Verdict::Broken)], vec![LINUX]),
        ("a named platform whose newest failed", vec![LINUX], vec![("a1", LINUX, Verdict::Failed)], vec![]),
        ("a named platform whose newest is proven", vec![LINUX], vec![("a1", LINUX, Verdict::Proven)], vec![]),
        ("a named platform whose newest is flaky", vec![LINUX], vec![("a1", LINUX, Verdict::Flaky)], vec![]),
        ("a platform named twice, in the order named", vec![MAC, LINUX, MAC], vec![], vec![MAC, LINUX]),
    ];
    for (name, named, receipts, expected) in rows {
        let named: Vec<String> = named.into_iter().map(String::from).collect();
        let stored: Vec<_> =
            receipts.into_iter().map(|(id, os, verdict)| fixture_stored(id, os, 10, verdict)).collect();
        let newest: BTreeMap<&str, _> = stored.iter().map(|s| (s.receipt.platform.as_str(), s)).collect();
        assert_eq!(missing_platforms(&named, &newest), expected, "{name}");
    }
}
