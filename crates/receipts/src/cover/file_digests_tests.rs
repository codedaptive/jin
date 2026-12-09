use super::{file_digests, CoverEntry, CoverRules, EntryContent};

#[test]
fn each_covered_path_maps_to_its_entry_digest() {
    let entries = [
        CoverEntry { path: "src/a".into(), content: EntryContent::file(false, b"abc".to_vec()) },
        CoverEntry { path: "bin/run".into(), content: EntryContent::file(true, b"abc".to_vec()) },
        CoverEntry { path: ".jin/index.json".into(), content: EntryContent::Link { target: "x".into() } },
        CoverEntry { path: "notes.md".into(), content: EntryContent::Link { target: "x".into() } },
    ];
    let rules = CoverRules { ignore: vec!["*.md".into()], also: Vec::new() };
    let digests = file_digests(&entries, &rules);
    let listed: Vec<(&str, &str)> = digests.iter().map(|(p, d)| (p.as_str(), d.as_str())).collect();
    assert_eq!(
        listed,
        [
            ("bin/run", "d6187b239bcb235fc981e514503d0cf23719f25b8b1be7df9e5836e93298aeca"),
            ("src/a", "37478d8720326282bd41b6c02edd710ec53b63c6880be1b9bba9212da5b82694"),
        ]
    );
}
