use crate::folder_prefixes::folder_prefixes;

#[test]
fn folder_prefixes_yields_the_path_at_each_component() {
    let rows: [(&str, &[&str]); 3] = [
        ("a/b/c", &["a", "a/b", "a/b/c"]),
        ("a", &["a"]),
        ("", &[""]),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(path, want)| {
            let got: Vec<&str> = folder_prefixes(path).collect();
            (got != *want).then(|| format!("{path:?}: want {want:?}, got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
