// codechi:test zut
use super::passed_over;

#[test]
fn passed_over_passes_over_the_walks_names() {
    for (rel, folder, tracked, expected) in [
        ("__pycache__", false, false, true),
        ("__pycache__", true, true, true),
        ("a/.pytest_cache", true, true, true),
        (".venv", true, false, true),
        (".venv", true, true, false),
        (".env", false, false, false),
        ("target", true, false, true),
        ("state", true, false, true),
        ("src", true, false, false),
        ("__pycache__notes", false, false, false),
    ] {
        let actual = passed_over(rel, folder, |r| r == "state", |r| r == "target", |_| tracked);
        assert_eq!(actual, expected, "{rel} folder={folder} tracked={tracked}");
    }
}
