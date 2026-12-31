// codechi:test zut
use crate::runner_path::runner_path;

#[test]
fn runner_path_reads_the_path_of_its_own_runners_key() {
    for (source, runner, expected) in [
        ("py:.", "py", Some("")),
        ("py:a", "py", Some("a")),
        ("py:", "py", None),
        ("py:a", "p", None),
        ("pyx:a", "py", None),
        ("py:a/b", "py", Some("a/b")),
    ] {
        assert_eq!(runner_path(source, runner), expected, "{source} for {runner}");
    }
}
