// codechi:test zut
use crate::named_files::named_files;

#[test]
fn named_files_cases() {
    for (detail, expected) in [
        ("2 files differ on disk from the index: a.rs, b/c.rs", Some(vec!["a.rs", "b/c.rs"])),
        ("1 file differs on disk from the index: x.rs", Some(vec!["x.rs"])),
        ("pending: skip.rs", Some(vec!["skip.rs"])),
        ("pending: a.rs, b.rs", Some(vec!["a.rs", "b.rs"])),
        ("two pending", None),
        ("7 files differ on disk from the index: a, b, +5 more", None),
        ("pending: a, +2 more", None),
        ("3 files differ on disk from the index: ", None),
        ("pending: ", None),
        ("1 file pending in Ting's index", None),
    ] {
        assert_eq!(named_files(detail), expected, "{detail:?}");
    }
}
