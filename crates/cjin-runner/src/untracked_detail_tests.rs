// codechi:test zut
use super::untracked_detail;

#[test]
fn untracked_detail_names_each_path_once_in_first_occurrence_order() {
    let mut failed = Vec::new();
    for (subject, paths, expected) in [
        ("Cargo build", vec!["b.rs", "a.rs", "b.rs"], "failed\nb.rs was read by the Cargo build, and git does not track it.\na.rs was read by the Cargo build, and git does not track it."),
        ("pytest collection", vec!["b.py", "a.py", "b.py"], "failed\nb.py was read by the pytest collection, and git does not track it.\na.py was read by the pytest collection, and git does not track it."),
        ("pytest collection", vec![], "failed"),
    ] {
        let paths: Vec<String> = paths.into_iter().map(str::to_owned).collect();
        let actual = untracked_detail("failed", &paths, subject);
        if actual != expected { failed.push((subject, paths, actual, expected)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
