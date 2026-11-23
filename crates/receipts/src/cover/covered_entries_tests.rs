use super::{covered_entries, CoverEntry, CoverRules, EntryContent};

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: b"x".to_vec() } }
}

fn paths(entries: &[&CoverEntry]) -> Vec<String> {
    entries.iter().map(|entry| entry.path.clone()).collect()
}

fn rules(ignore: &[&str], also: &[&str]) -> CoverRules {
    CoverRules {
        ignore: ignore.iter().map(|s| s.to_string()).collect(),
        also: also.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn tensile_paths_are_dropped_and_the_rest_sorted() {
    let entries = [
        file("src/b.rs"),
        file("validation/tensile/unit/0123456789abcdef.json"),
        file(".tensile/index.json"),
        file("README"),
        file("src/a.rs"),
    ];
    let covered = covered_entries(&entries, &CoverRules::default());
    assert_eq!(paths(&covered), ["README", "src/a.rs", "src/b.rs"]);
}

#[test]
fn ignored_entries_are_dropped() {
    let entries = [file("src/a.rs"), file("notes.md"), file("docs/x.md"), file("target/out")];
    let covered = covered_entries(&entries, &rules(&["*.md", "target/"], &[]));
    assert_eq!(paths(&covered), ["src/a.rs"]);
}

#[test]
fn also_beats_ignore_for_the_path_and_under_it() {
    let entries = [file("docs/x.md"), file("docs/keep/y.md"), file("docs/keeper/z.md"), file("pin.md")];
    let covered = covered_entries(&entries, &rules(&["*.md"], &["docs/keep", "pin.md"]));
    assert_eq!(paths(&covered), ["docs/keep/y.md", "pin.md"]);
}

#[test]
fn also_never_brings_back_a_tensile_path() {
    let entries = [file("validation/tensile/unit/a.json"), file("src/a.rs")];
    let covered = covered_entries(&entries, &rules(&[], &["validation/tensile"]));
    assert_eq!(paths(&covered), ["src/a.rs"]);
}

#[test]
fn also_items_are_read_as_cover_items() {
    // checks refuses globs in `also`; the glob rows prove covered_entries' reading of what a CoverRules holds, not a
    // check file's.
    let rows: [(&str, &str, &[&str], &[&str]); 4] = [
        ("src/*.rs", "*", &["src/a.rs", "src/sub/c.rs", "README"], &["src/a.rs"]),
        ("nope/*.rs", "*", &["src/a.rs", "README"], &[]),
        (
            "*",
            "*",
            &["README", "src/a.rs", "validation/tensile/unit/r.json", ".tensile/index.json"],
            &["README", "src/a.rs"],
        ),
        (".", "*.md", &["notes.md", "src/a.rs"], &["notes.md", "src/a.rs"]),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(also, ignore, input, expected)| {
            let entries: Vec<CoverEntry> = input.iter().map(|path| file(path)).collect();
            let actual = paths(&covered_entries(&entries, &rules(&[*ignore], &[*also])));
            (actual != *expected).then(|| format!("also {also:?}, ignore {ignore:?}: {actual:?}, want {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "rows wrong: {wrong:#?}");
}
