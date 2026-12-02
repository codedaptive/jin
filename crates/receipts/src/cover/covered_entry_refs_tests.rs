use super::{covered_entry_refs, CoverEntry, CoverRules, EntryContent};

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: b"x".to_vec() } }
}

#[test]
fn gives_back_the_callers_own_entries() {
    let entries = [file("src/b.rs"), file("notes.md"), file("src/a.rs")];
    let borrowed: Vec<&CoverEntry> = entries.iter().collect();
    let rules = CoverRules { ignore: vec!["*.md".into()], also: Vec::new() };
    let covered = covered_entry_refs(&borrowed, &rules);
    let own = [&entries[2], &entries[0]];
    assert_eq!(covered.len(), own.len());
    assert!(covered.iter().zip(own).all(|(got, want)| std::ptr::eq(*got, want)), "not the caller's entries");
}
