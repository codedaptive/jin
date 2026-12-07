use super::{code_hash, code_hash_borrowed, CoverEntry, CoverRules, EntryContent};

#[test]
fn borrowed_entries_hash_like_owned_entries() {
    let entries = vec![
        CoverEntry { path: "src/z".into(), content: EntryContent::file(false, b"z".to_vec()) },
        CoverEntry { path: "build/out.log".into(), content: EntryContent::file(false, b"ignored".to_vec()) },
        CoverEntry { path: "src/link".into(), content: EntryContent::Link { target: "a".into() } },
        CoverEntry { path: "jin.toml".into(), content: EntryContent::file(false, b"config".to_vec()) },
        CoverEntry { path: "src/run".into(), content: EntryContent::file(true, b"run".to_vec()) },
        CoverEntry { path: "validation/jin/unit/x.json".into(), content: EntryContent::file(false, vec![]) },
        CoverEntry { path: "src/a".into(), content: EntryContent::file(false, b"a".to_vec()) },
    ];
    let rules = CoverRules { ignore: vec!["*.log".into()], also: vec![] };
    let borrowed: Vec<_> = entries.iter().collect();
    assert_eq!(code_hash_borrowed(&borrowed, &rules), code_hash(&entries, &rules));
}
