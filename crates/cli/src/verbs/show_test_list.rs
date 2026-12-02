//! show_test_list: a receipt's test names as plain lines, for `ccjin show --tests`.
use receipts::FailingTest;

/// What the list counts as one test; `ccjin show --tests` prints it under the names and as `tests_note` in JSON.
pub(super) const TESTS_NOTE: &str = "one entry per test the tool reports; a loop inside a test is one entry";

/// One line per name in `names`, in their order, with "  failed" after each name `failures` holds, then the note
/// on what one entry is. No `next:` line: the verb adds it.
pub fn show_test_list(names: &[String], failures: &[FailingTest]) -> String {
    let mut out = String::new();
    for name in names {
        let failed = if failures.iter().any(|f| &f.name == name) { "  failed" } else { "" };
        out.push_str(&format!("{name}{failed}\n"));
    }
    out.push_str(TESTS_NOTE);
    out.push('\n');
    out
}
