use super::in_receipt_folders::in_receipt_folders;

#[test]
fn in_receipt_folders_takes_the_receipt_folders_and_what_is_under_them() {
    let rows: [(&str, bool); 14] = [
        ("validation/jin", true),
        ("validation/jin/", true),
        ("validation/jin/r/receipt.json", true),
        (".jin", true),
        (".jin/a", true),
        ("jin.toml", false),
        ("sub/jin.toml", false),
        ("validation/jin.toml", false),
        ("validation/jinx", false),
        (".jinx/a", false),
        ("a/validation/jin/r", false),
        ("validation/jin.json", false),
        ("src/a.rs", false),
        ("", false),
    ];
    let mut failures = Vec::new();
    for (path, expected) in rows {
        let got = in_receipt_folders(path);
        if got != expected {
            failures.push(format!("{path:?}: expected {expected}, got {got}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
