use std::collections::BTreeMap;

use crate::directory::test_receipt;
use crate::receipt::Verdict;

use super::{mismatch_of, Here, Mismatch};

fn tools(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(tool, version)| ((*tool).into(), (*version).into())).collect()
}

fn tool(name: &str, recorded: &str, current: Option<&str>) -> Option<Mismatch> {
    Some(Mismatch::Tool { name: name.into(), recorded: recorded.into(), current: current.map(Into::into) })
}

#[test]
fn mismatch_of_names_the_platform_or_the_first_tool_that_differs() {
    let here_tools = &[("cargo", "1.80"), ("rustc", "1.80"), ("swiftc", "(unreadable)")][..];
    let rows = [
        ("same platform, same tools", "macos-arm64", &[("cargo", "1.80")][..], None),
        ("no tools recorded", "macos-arm64", &[][..], None),
        (
            "platform differs",
            "linux-x86_64",
            &[("cargo", "1.80")][..],
            Some(Mismatch::Platform { recorded: "linux-x86_64".into(), current: "macos-arm64".into() }),
        ),
        ("a tool version differs", "macos-arm64", &[("cargo", "1.79")][..], tool("cargo", "1.79", Some("1.80"))),
        (
            "a recorded tool this machine lacks",
            "macos-arm64",
            &[("cargo", "1.80"), ("swift", "6.0")][..],
            tool("swift", "6.0", None),
        ),
        (
            "unreadable recorded and unreadable here",
            "macos-arm64",
            &[("swiftc", "(unreadable)")][..],
            tool("swiftc", "(unreadable)", Some("(unreadable)")),
        ),
        ("unreadable now", "macos-arm64", &[("swiftc", "1.80")][..], tool("swiftc", "1.80", Some("(unreadable)"))),
        (
            "two tools differing",
            "macos-arm64",
            &[("rustc", "1.79"), ("cargo", "1.79")][..],
            tool("cargo", "1.79", Some("1.80")),
        ),
    ];
    let here = Here { platform: "macos-arm64".into(), tools: tools(here_tools) };
    for (name, platform, recorded, expected) in rows {
        let mut receipt = test_receipt("unit", platform, 10, Verdict::Proven, &[]).0.receipt;
        receipt.tools = tools(recorded);
        assert_eq!(mismatch_of(&receipt, &here), expected, "{name}");
    }
}
