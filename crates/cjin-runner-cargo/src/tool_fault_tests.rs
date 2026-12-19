#[test]
fn tool_fault_prefixes_only_unshaped_errors() {
    let shaped = "4:rustc: rustc -vV: not installed\ntool fault: tool-missing; slower path: rustc installed, then the same command";
    for (input, expected) in [("cargo: boom", "4:cargo: boom"), (shaped, shaped)] {
        assert_eq!(super::tool_fault::tool_fault(input.into()), expected, "{input}");
    }
}
