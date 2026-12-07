use super::mismatch_text;
use receipts::Mismatch;

#[test]
fn mismatch_text_names_the_platform_or_the_tool_that_differs() {
    let rows = [
        (
            "platform",
            Mismatch::Platform { recorded: "linux-x86_64".into(), current: "macos-aarch64".into() },
            "was made on linux-x86_64, this machine is macos-aarch64",
        ),
        (
            "tool with a version here",
            Mismatch::Tool { name: "cargo".into(), recorded: "1.0".into(), current: Some("2.0".into()) },
            "records cargo 1.0, this machine has 2.0",
        ),
        (
            "tool with no version here",
            Mismatch::Tool { name: "rustc".into(), recorded: "1.80.0".into(), current: None },
            "records rustc 1.80.0, this machine has none",
        ),
    ];
    for (name, mismatch, expected) in rows {
        assert_eq!(mismatch_text(&mismatch), expected, "{name}");
    }
}
