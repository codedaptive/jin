use super::in_sparse_patterns::in_sparse_patterns;

#[test]
fn in_sparse_patterns_matches_whole_leading_components() {
    let rows: [(&str, &str, &[&str], bool); 9] = [
        ("the whole repository", "a/b/c.rs", &["."], true),
        ("an exact file", "a.txt", &["a.txt"], true),
        ("a file under a folder", "a/f", &["a"], true),
        ("a deeper path", "a/x/h", &["a"], true),
        ("a sibling sharing a prefix", "ab/g", &["a"], false),
        ("a file sharing a prefix", "a.txt", &["a"], false),
        ("a parent of the pattern", "a", &["a/x"], false),
        ("no patterns", "a/f", &[], false),
        ("the second of several patterns", "lib/m.rs", &["src", "lib"], true),
    ];
    for (name, path, patterns, expected) in rows {
        let patterns: Vec<String> = patterns.iter().map(|pattern| pattern.to_string()).collect();
        assert_eq!(in_sparse_patterns(path, &patterns), expected, "row {name}");
    }
}
