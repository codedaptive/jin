use checks::{Check, Cover};
use receipts::{CoverEntry, EntryContent};

use super::cover_check::cover_check;
use super::covered_changes::covered_changes;
use super::covered_hash_over::covered_hash_over;

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

/// A cargo check covering `src`, with `gen.rs` ignored.
fn cargo_check() -> Check {
    let mut check = cover_check(Cover::Paths(vec!["src".into()]), Some("cargo"));
    check.ignore = vec!["gen.rs".into()];
    check
}

type Row = (&'static str, Vec<CoverEntry>, Vec<CoverEntry>, &'static [&'static str]);

fn rows() -> Vec<Row> {
    let base = || vec![file("src/a.rs", b"a"), file("src/b.rs", b"b")];
    vec![
        ("pin file added", base(), [base(), vec![file("Cargo.lock", b"lock")]].concat(), &["Cargo.lock"]),
        ("file changed", base(), vec![file("src/a.rs", b"A"), file("src/b.rs", b"b")], &["src/a.rs"]),
        ("file removed", base(), vec![file("src/a.rs", b"a")], &["src/b.rs"]),
        (
            "uncovered paths changed",
            [base(), vec![file("src/jin.toml", b"1"), file("src/gen.rs", b"1"), file("lib/x.rs", b"1")]].concat(),
            [base(), vec![file("src/jin.toml", b"2"), file("src/gen.rs", b"2"), file("lib/x.rs", b"2")]].concat(),
            &[],
        ),
        (
            "five changed, given unsorted",
            base(),
            vec![
                file("src/c.rs", b"c"),
                file("src/b.rs", b"B"),
                file("src/_.rs", b"_"),
                file("src/a.rs", b"A"),
                file("src/B.rs", b"B"),
            ],
            &["src/B.rs", "src/_.rs", "src/a.rs", "src/b.rs", "src/c.rs"],
        ),
    ]
}

#[test]
fn covered_changes_names_the_covered_paths_that_differ_sorted_by_bytes() {
    let check = cargo_check();
    let failures: Vec<String> = rows()
        .into_iter()
        .filter_map(|(name, before, after, want)| {
            let got = covered_changes(&before, &after, &check, &[]);
            (got != want).then(|| format!("{name}: want {want:?}, got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn covered_changes_is_empty_exactly_when_the_covered_hash_agrees() {
    let check = cargo_check();
    let failures: Vec<&str> = rows()
        .into_iter()
        .filter(|(_, before, after, _)| {
            let hash_differs = covered_hash_over(before, &check, &[]) != covered_hash_over(after, &check, &[]);
            hash_differs == covered_changes(before, after, &check, &[]).is_empty()
        })
        .map(|row| row.0)
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}
