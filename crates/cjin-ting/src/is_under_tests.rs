// codechi:test zut
use crate::is_under;

#[test]
fn is_under_matches_only_whole_path_components() {
    let rows = [
        ("src/a.rs", "", true),
        ("src/a.rs", "src", true),
        ("src", "src", true),
        ("srcs/a.rs", "src", false),
        ("lib/a.rs", "src", false),
    ];
    let failures: Vec<_> = rows.into_iter().filter(|&(path, under, expected)| is_under(path, under) != expected).collect();
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
