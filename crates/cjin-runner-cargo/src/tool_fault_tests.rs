#[test]
fn tool_fault_prefixes_only_unshaped_errors() {
    let shaped = "4:rustc: rustc -vV: not installed\ntool fault: tool-missing; slower path: rustc installed, then the same command";
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(5), true, "listing-timeout");
    let stop = cjin_runner::told_to_stop("cargo metadata");
    for (input, expected) in [
        ("cargo: boom", "4:cargo: boom"),
        (shaped, shaped),
        (bound.as_str(), bound.as_str()),
        (stop.as_str(), stop.as_str()),
    ] {
        assert_eq!(super::tool_fault::tool_fault(input.into()), expected, "{input}");
    }
}
