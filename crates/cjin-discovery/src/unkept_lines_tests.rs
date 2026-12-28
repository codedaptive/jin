// codechi:test zut
use crate::{unkept_lines, Refused};

#[test]
fn unkept_lines_in_push_order() {
    for (label, pushed, expected) in [
        ("none", &[][..], &[][..]),
        ("one", &[("a.rs", "ending")][..], &["ending"][..]),
        ("ending first", &[("a.rs", "ending"), ("b.rs", "later"), ("a.rs", "last")][..], &["ending", "later", "last"][..]),
    ] {
        let refused = Refused {
            unkept: pushed.iter().map(|(s, l)| (s.to_string(), l.to_string(), vec![])).collect(),
            ..Refused::default()
        };
        assert_eq!(unkept_lines(&refused), expected, "{label}");
    }
}
