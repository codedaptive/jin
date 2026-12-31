use super::read_name;
use crate::written_name;

#[test]
fn reads_written_names() {
    for (written, expected) in [
        (".", Some("")),
        ("", None),
        ("crates/a", Some("crates/a")),
        ("a/b.py", Some("a/b.py")),
    ] {
        assert_eq!(read_name(written), expected, "{written:?}");
    }
    for path in ["", "crates/a", "a/b.py", "src"] {
        assert_eq!(read_name(written_name(path)), Some(path), "{path:?}");
    }
}
