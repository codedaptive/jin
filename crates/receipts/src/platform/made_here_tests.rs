use std::collections::BTreeMap;

use crate::directory::test_receipt;
use crate::receipt::Verdict;

use super::{made_here, Here};

fn tools(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(tool, version)| ((*tool).into(), (*version).into())).collect()
}

#[test]
fn made_here_needs_the_platform_and_every_recorded_tool_version() {
    let rows = [
        ("same platform, same tools", "macos-arm64", &[("cargo", "1.80")][..], true),
        ("same platform, no tools recorded", "macos-arm64", &[][..], true),
        ("another platform", "linux-x86_64", &[("cargo", "1.80")][..], false),
        ("a recorded tool at another version", "macos-arm64", &[("cargo", "1.79")][..], false),
        ("a recorded tool this machine lacks", "macos-arm64", &[("cargo", "1.80"), ("swift", "6.0")][..], false),
    ];
    let here = Here { platform: "macos-arm64".into(), tools: tools(&[("cargo", "1.80"), ("rustc", "1.80")]) };
    for (name, platform, recorded, expected) in rows {
        let mut receipt = test_receipt("unit", platform, 10, Verdict::Proven, &[]).0.receipt;
        receipt.tools = tools(recorded);
        assert_eq!(made_here(&receipt, &here), expected, "{name}");
    }
}
