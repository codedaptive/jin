// codechi:test zut
use crate::stale_names;

#[test]
fn stale_names_rows() {
    let rows = [
        ("pending: a.rs", Some(vec!["a.rs".into()])),
        ("pending: b.rs, a.rs", Some(vec!["b.rs".into(), "a.rs".into()])),
        ("3 files differ on disk from the index: a.rs, a.rs, skip.rs", None),
        ("2 files differ on disk from the index", None),
        ("7 files differ on disk from the index: skip.rs, a.rs, +5 more", None),
        ("1 file changed", None),
        ("2 files differ on disk from the index: ", None),
    ];
    for (detail, expected) in rows {
        assert_eq!(stale_names(detail), expected, "{detail}");
    }
}
