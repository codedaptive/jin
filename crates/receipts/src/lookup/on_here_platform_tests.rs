use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::Verdict;

use super::{fixture_receipt, on_here_platform, Narrowing};

#[test]
fn on_here_platform_keeps_this_platform_and_named_others_under_here() {
    let here = |platform: &str| Narrowing {
        here: Some(Here { platform: platform.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) }),
        ..Default::default()
    };
    let none: &[&str] = &[];
    let both: &[&str] = &["macos-arm64", "linux-x86_64"];
    // Each row: case, receipt's platform, narrowing, named platforms, takes part.
    let rows = [
        ("here None: any platform", "linux-x86_64", Narrowing::default(), none, true),
        ("here: the same platform", "macos-arm64", here("macos-arm64"), none, true),
        ("here: another platform", "linux-x86_64", here("macos-arm64"), none, false),
        ("here: a named other platform", "linux-x86_64", here("macos-arm64"), both, true),
        ("here: an unnamed other platform with platforms named", "windows-x86_64", here("macos-arm64"), both, false),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, platform, narrowing, named, expected)| {
        let platforms: Vec<String> = named.iter().map(|p| (*p).into()).collect();
        let got = on_here_platform(&fixture_receipt("a1", platform, 10, Verdict::Proven), &narrowing, &platforms);
        (got != expected).then_some((case, got))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
