use super::unmatched_globs::unmatched_globs;
use checks::{Check, CheckFile, Cover};

/// The check files of `text` at tensile.toml, and the checks read from them, each path item counted as in the repo.
pub(super) fn read(text: &str) -> (Vec<CheckFile>, Vec<Check>) {
    let files = vec![CheckFile { path: "tensile.toml".into(), text: text.into() }];
    let checked = checks::read_checks(&files, &|_| true);
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    (files, checked.checks)
}

/// One check `a` at tensile.toml:2:6 covering `covers`, its list at line 4.
pub(super) fn one_check(covers: &str) -> String {
    format!("[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = {covers}\n")
}

#[test]
fn unmatched_globs_places_a_cover_it_cannot_place_at_the_check() {
    let (files, mut checks) = read(&one_check(r#"["src/*.rs"]"#));
    // a cover the caller replaced no longer matches the list written in the file, so its items cannot be placed.
    checks[0].cover = Cover::Paths(vec!["x/*".to_string(), "y".to_string()]);
    assert_eq!(unmatched_globs(&checks[0], &files, &["src/a.rs".to_string()]), [("x/*", 2, 6)]);
}
