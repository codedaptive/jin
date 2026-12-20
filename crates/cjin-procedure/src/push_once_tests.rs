// codechi:test zut
use crate::push_once::push_once;

#[test]
fn appends_only_new_lines() {
    for (line, expected) in [
        ("first", vec!["first", "second"]),
        ("third", vec!["first", "second", "third"]),
    ] {
        let mut lines = vec!["first".to_owned(), "second".to_owned()];
        push_once(&mut lines, line.to_owned());
        assert_eq!(lines, expected, "{line}");
    }
}
