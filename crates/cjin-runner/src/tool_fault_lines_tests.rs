#[test]
fn tool_fault_lines_formats_reason_and_slower_path() {
    for (tool, command, cause, reason, expected) in [
        (
            "rustc", "rustc -vV", "not installed", "tool-missing",
            "4:rustc: rustc -vV: not installed\ntool fault: tool-missing; slower path: rustc installed, then the same command",
        ),
        (
            "rustc", "rustc -vV", "printed no host: line", "tool-failed",
            "4:rustc: rustc -vV: printed no host: line\ntool fault: tool-failed; slower path: rustc -vV run by hand until it answers, then the same command",
        ),
    ] {
        let actual = crate::tool_fault_lines(tool, command, cause, reason);
        assert_eq!(actual, expected, "{reason}");
        assert!(actual.starts_with("4:") && !actual.starts_with("4:4:"), "{reason}: {actual}");
        assert_eq!(actual.lines().count(), 2, "{reason}");
    }
}
