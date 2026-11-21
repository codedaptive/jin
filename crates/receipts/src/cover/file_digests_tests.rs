use super::{file_digests, CoverEntry, CoverRules, EntryContent};

#[test]
fn each_covered_path_maps_to_its_entry_digest() {
    let entries = [
        CoverEntry { path: "src/a".into(), content: EntryContent::File { executable: false, bytes: b"abc".to_vec() } },
        CoverEntry { path: "bin/run".into(), content: EntryContent::File { executable: true, bytes: b"abc".to_vec() } },
        CoverEntry { path: ".tensile/index.json".into(), content: EntryContent::Link { target: "x".into() } },
        CoverEntry { path: "notes.md".into(), content: EntryContent::Link { target: "x".into() } },
    ];
    let rules = CoverRules { ignore: vec!["*.md".into()], also: Vec::new() };
    let digests = file_digests(&entries, &rules);
    let listed: Vec<(&str, &str)> = digests.iter().map(|(p, d)| (p.as_str(), d.as_str())).collect();
    assert_eq!(
        listed,
        [
            ("bin/run", "a080a5022d6064001b1fbb17912bfe84b0e5b570004b6dfb72043add7b594b5c"),
            ("src/a", "40eb29fe4dafad4ea73cb8aebd0e3068407b0faeabd04394dccde1e4f5cf329c"),
        ]
    );
}
