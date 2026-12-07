use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::cover_refs_at;

fn check(cover: Cover) -> Check {
    Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover)
}

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, path.as_bytes().to_vec()) }
}

#[test]
fn cover_refs_at_borrows_the_covered_entries_from_the_given_slice() {
    let entries: Vec<CoverEntry> =
        ["src/a.rs", "README.md", ".jin/lock", "out/results.xml", "src/b/c.rs"].into_iter().map(file).collect();
    // name, the check, the indexes into `entries` of what it covers, in order.
    let rows: [(&str, Check, &[usize]); 3] = [
        ("a paths cover", check(Cover::Paths(vec!["src".into()])), &[0, 4]),
        ("the whole repository, never-covered left out", check(Cover::Repository), &[0, 1, 3, 4]),
        (
            "the results file left out",
            Check { results: Some("out/results.xml".into()), ..check(Cover::Repository) },
            &[0, 1, 4],
        ),
    ];
    for (name, check, expected) in rows {
        let got = cover_refs_at(&runners::EntriesReader::new(&entries), &check, &entries).unwrap();
        assert_eq!(got.len(), expected.len(), "{name}");
        for (entry, index) in got.into_iter().zip(expected) {
            assert!(std::ptr::eq(entry, &entries[*index]), "{name}: {} is not entry {index}", entry.path);
        }
    }
}
