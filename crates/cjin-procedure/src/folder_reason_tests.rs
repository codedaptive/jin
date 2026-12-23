// codechi:test zut
use crate::folder_reason::folder_reason;

#[test]
fn folder_reason_counts_changes() {
    let mut failures = Vec::new();
    for (folder, changed, expected) in [
        ("a/b", 1, "it is built from the files of a/b, and 1 changed file lies under it"),
        ("a", 3, "it is built from the files of a, and 3 changed files lie under it"),
    ] {
        let actual = folder_reason(folder, changed);
        if actual != expected {
            failures.push(format!("{folder}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
