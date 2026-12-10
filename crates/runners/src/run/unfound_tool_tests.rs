use std::cell::RefCell;
use std::path::{Path, PathBuf};
use super::unfound_tool::unfound_tool;
use receipts::{Outcome, Verdict};

#[test]
fn unfound_tool_cases() {
    let cases = [
        ("bare", "jq", false, Verdict::NotAvailable, "jq", None),
        ("outside", "/opt/x/y", false, Verdict::NotAvailable, "/opt/x/y", None),
        (
            "relative missing",
            "./scripts/x.sh",
            false,
            Verdict::Broken,
            "./scripts/x.sh is in the repository but missing",
            Some("/repo/sub/scripts/x.sh"),
        ),
        (
            "relative no exec",
            "./scripts/x.sh",
            true,
            Verdict::Broken,
            "./scripts/x.sh is in the repository but cannot be executed",
            Some("/repo/sub/scripts/x.sh"),
        ),
        (
            "absolute no exec",
            "/repo/sub/run.sh",
            true,
            Verdict::Broken,
            "/repo/sub/run.sh is in the repository but cannot be executed",
            Some("/repo/sub/run.sh"),
        ),
    ];
    let mut failures = Vec::new();
    for (label, tool, present, verdict, reason, expected_path) in cases {
        let asked = RefCell::new(Vec::<PathBuf>::new());
        let actual = unfound_tool(tool.to_owned(), &[Path::new("/repo")], Path::new("/repo/sub"), |path| {
            asked.borrow_mut().push(path.to_path_buf());
            present
        });
        let expected = Outcome { verdict, reason: reason.to_owned(), exit_code: None };
        if actual != expected { failures.push(format!("{label}: expected {expected:?}, got {actual:?}")); }
        if let Some(path) = expected_path {
            if !asked.borrow().iter().any(|p| p == Path::new(path)) {
                failures.push(format!("{label}: expected existence query for {path}, got {:?}", asked.borrow()));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
