use std::fs;

use tempfile::TempDir;

use super::remove_orphan_scopes;

#[test]
fn remove_orphan_scopes_removes_only_a_scope_with_no_receipt_beside_it() {
    // (file planted, kept after the sweep)
    let rows = [
        ("a1.scope", true),
        ("a1.json", true),
        ("b2.scope", false),
        ("c3.json", true),
        ("notes.txt", true),
    ];
    let folder = TempDir::new().unwrap();
    for (file, _) in rows {
        fs::write(folder.path().join(file), "{}").unwrap();
    }

    remove_orphan_scopes(folder.path()).unwrap();

    let failures: Vec<String> = rows
        .iter()
        .filter(|(file, kept)| folder.path().join(file).exists() != *kept)
        .map(|(file, kept)| format!("{file}: expected kept={kept}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(remove_orphan_scopes(&folder.path().join("absent")).is_ok());
}
