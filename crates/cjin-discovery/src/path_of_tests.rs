use crate::path_of::path_of;

#[test]
fn path_of_reads_the_written_name_after_the_runner() {
    for (source, expected) in [
        ("py:a", Some("a")),
        ("py:a:b", Some("a:b")),
        ("rs:.", Some("")),
        ("rs:", None),
        ("py", None),
        ("", None),
    ] {
        assert_eq!(path_of(source), expected, "{source:?}");
    }
}
