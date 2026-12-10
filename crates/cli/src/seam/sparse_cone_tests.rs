use super::sparse_cone::sparse_cone;

#[test]
fn sparse_cone_is_true_only_for_a_read_of_true() {
    let rows: &[(&str, Option<i32>, &[u8], bool)] = &[
        ("true", Some(0), b"true\n", true),
        ("false", Some(0), b"false\n", false),
        ("absent key", Some(1), b"", false),
        ("git failed", Some(128), b"true\n", false),
        ("killed", None, b"", false),
    ];
    let mut failures = Vec::new();
    for (name, code, stdout, expected) in rows {
        let got = sparse_cone(*code, stdout);
        if got != *expected { failures.push(format!("{name}: got {got}, expected {expected}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
