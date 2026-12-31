// codechi:test zut
use crate::listing_failed::listing_failed;

#[test]
fn listing_failed_rows() {
    let rows = [
        (
            "exit code and trailing blank line",
            "pkg",
            Some(4),
            "",
            "ERROR: file or directory not found: x\n\n",
            "Listing pkg failed (exit 4): ERROR: file or directory not found: x\nERROR: file or directory not found: x\n",
        ),
        (
            "deadline with empty output",
            "pkg",
            None,
            "it passed its 60 s deadline",
            "",
            "Listing pkg failed (it passed its 60 s deadline)",
        ),
        (
            "unclear failure",
            "pkg",
            None,
            "",
            "boom",
            "Listing pkg failed (unclear): boom\nboom",
        ),
        (
            "last twenty lines",
            "pkg",
            Some(2),
            "",
            "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\nl11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\nl21\nl22\nl23\nl24\nl25",
            "Listing pkg failed (exit 2): l25\nl6\nl7\nl8\nl9\nl10\nl11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\nl21\nl22\nl23\nl24\nl25",
        ),
    ];
    let mut failures = Vec::new();
    for (name, root, code, why, output, expected) in rows {
        let actual = listing_failed(root, code, why, output);
        if actual != expected {
            failures.push((name, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
