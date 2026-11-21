use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::covered_hash::covered_hash;

fn file(path: &str, executable: bool, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable, bytes: bytes.to_vec() } }
}

fn src_check(runner: Option<&str>) -> checks::Check {
    cover_check(Cover::Paths(vec!["src".into()]), runner)
}

#[test]
fn it_is_code_hash_over_the_covered_subset() {
    let entries = [file("README", false, b"r"), file("src/a.rs", false, b"a"), file("srcx/b.rs", false, b"b")];
    let expected = code_hash(&[file("src/a.rs", false, b"a")], &CoverRules::default());
    assert_eq!(covered_hash(&entries, &src_check(None)), expected);
}

#[test]
fn an_entry_outside_a_path_cover_leaves_it_unchanged() {
    let base = [file("src/a.rs", false, b"a")];
    let more = [file("src/a.rs", false, b"a"), file("docs/x.md", false, b"x")];
    assert_eq!(covered_hash(&more, &src_check(None)), covered_hash(&base, &src_check(None)));
}

#[test]
fn a_changed_results_file_leaves_it_unchanged() {
    let mut check = cover_check(Cover::Repository, None);
    check.results = Some("out/results.xml".into());
    let before = [file("src/a.rs", false, b"a"), file("out/results.xml", false, b"<old/>")];
    let after = [file("src/a.rs", false, b"a"), file("out/results.xml", false, b"<new/>")];
    assert_eq!(covered_hash(&after, &check), covered_hash(&before, &check));
}

#[test]
fn a_changed_covered_file_or_executable_bit_changes_it() {
    let check = src_check(None);
    let original = covered_hash(&[file("src/a.rs", false, b"a")], &check);
    assert_ne!(covered_hash(&[file("src/a.rs", false, b"b")], &check), original);
    assert_ne!(covered_hash(&[file("src/a.rs", true, b"a")], &check), original);
}

#[test]
fn a_pinning_file_changes_it_for_a_cargo_check_only() {
    let base = [file("src/a.rs", false, b"a")];
    let pinned = [file("src/a.rs", false, b"a"), file("Cargo.lock", false, b"lock")];
    let cargo = src_check(Some("cargo"));
    let junit = src_check(Some("junit"));
    assert_ne!(covered_hash(&pinned, &cargo), covered_hash(&base, &cargo));
    assert_eq!(covered_hash(&pinned, &junit), covered_hash(&base, &junit));
}

#[test]
fn ignore_drops_a_covered_file_unless_also_names_it() {
    let base = [file("src/a.rs", false, b"a")];
    let more = [file("src/a.rs", false, b"a"), file("src/notes.md", false, b"n")];
    let mut ignoring = src_check(None);
    ignoring.ignore = vec!["*.md".into()];
    assert_eq!(covered_hash(&more, &ignoring), covered_hash(&base, &ignoring));
    ignoring.also = vec!["src/notes.md".into()];
    assert_ne!(covered_hash(&more, &ignoring), covered_hash(&base, &ignoring));
}
