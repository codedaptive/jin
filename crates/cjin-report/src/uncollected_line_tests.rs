// codechi:test zut
use crate::uncollected_line;

#[test]
fn names_root_tool_and_file_and_preserves_output() {
    let mut failed = Vec::new();
    for (root, tool, path, output, expected) in [
        (
            "py", "pytest", "tests/test_a.py", "SyntaxError: invalid syntax",
            "Listing py: pytest could not collect tests/test_a.py:\nSyntaxError: invalid syntax",
        ),
        (
            "kit", "cargo", "src/lib.rs", "error: missing type\n  --> src/lib.rs:3:5\n",
            "Listing kit: cargo could not collect src/lib.rs:\nerror: missing type\n  --> src/lib.rs:3:5\n",
        ),
    ] {
        let actual = uncollected_line(root, tool, path, output);
        if actual != expected {
            failed.push((tool, actual, expected));
        }
    }
    assert!(failed.is_empty(), "failed rows (tool, actual, expected): {failed:?}");
}
