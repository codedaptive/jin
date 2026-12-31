#[test]
fn tool_fault_prefixes_only_unshaped_errors() {
    let shaped = "4:rustc: rustc -vV: not installed\ntool fault: tool-missing; slower path: rustc installed, then the same command";
    let bound = crate::stopped_text("cargo metadata", std::time::Duration::from_secs(5), true, "listing-timeout");
    let stop = crate::told_to_stop("cargo metadata");
    for (input, expected) in [
        ("cargo: boom", "4:cargo: boom"),
        ("1:the build failed: error[E0308]", "1:the build failed: error[E0308]"),
        (shaped, shaped),
        (bound.as_str(), format!("4:{bound}").as_str()),
        (stop.as_str(), format!("4:{stop}").as_str()),
    ] {
        assert_eq!(crate::tool_fault(input.into()), expected, "{input}");
    }
}
