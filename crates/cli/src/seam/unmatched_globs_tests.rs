use super::unmatched_globs::unmatched_globs;
use checks::{Check, CheckFile, CheckIndex, Cover};
use std::cell::OnceCell;

/// The check files of `text` at jin.toml, and the checks read from them, each path item counted as in the repo.
pub(super) fn read(text: &str) -> (Vec<CheckFile>, Vec<Check>) {
    let files = vec![CheckFile { path: "jin.toml".into(), text: text.into() }];
    let checked = checks::read_checks(&files, &|_| true);
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    (files, checked.checks)
}

/// One check `a` at jin.toml:2:6 covering `covers`, its list at line 4.
pub(super) fn one_check(covers: &str) -> String {
    format!("[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = {covers}\n")
}

#[test]
fn unmatched_globs_places_a_cover_it_cannot_place_at_the_check() {
    let (files, mut checks) = read(&one_check(r#"["src/*.rs"]"#));
    // a cover the caller replaced no longer matches the list written in the file, so its items cannot be placed.
    checks[0].cover = Cover::Paths(vec!["x/*".to_string(), "y".to_string()]);
    let index = CheckIndex::new(&files);
    assert_eq!(unmatched_globs(&checks[0], &OnceCell::new(), &index, &["src/a.rs".to_string()]), [("x/*", 2, 6)]);
}

#[test]
fn unmatched_globs_initializes_positions_only_when_needed() {
    let rows = [
        ("matched", r#"["src/*.rs"]"#, vec!["src/a.rs".to_string()], None, None, vec![]),
        ("prefilled", r#"["none/*.rs"]"#, vec![], Some(vec![(9, 9)]), Some(vec![(9, 9)]), vec![("none/*.rs", 9, 9)]),
        ("unmatched", r#"["none/*.rs"]"#, vec![], None, Some(vec![(4, 11)]), vec![("none/*.rs", 4, 11)]),
    ];
    for (case, covers, paths, initial, expected_places, expected_globs) in rows {
        let (files, checks) = read(&one_check(covers));
        let places = OnceCell::new();
        if let Some(initial) = initial {
            places.set(initial).unwrap();
        }
        let index = CheckIndex::new(&files);
        assert_eq!(unmatched_globs(&checks[0], &places, &index, &paths), expected_globs, "{case}");
        assert_eq!(places.get(), expected_places.as_ref(), "{case}");
    }
}
