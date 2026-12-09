use std::collections::BTreeMap;

use super::{code_hash, code_hash_of_digests, entry_digest, file_digests, CoverEntry, CoverRules, EntryContent};

#[test]
fn digest_maps_hash_covered_paths_in_order() {
    let entries: Vec<_> = ["src/b", "build/out.log", "jin.toml", "validation/jin/unit/x.json", "src/a"]
        .into_iter()
        .map(|path| CoverEntry { path: path.into(), content: EntryContent::file(false, path.as_bytes().to_vec()) })
        .collect();
    let rules = CoverRules { ignore: vec!["*.log".into()], also: vec![] };
    let all = entries.iter().map(|entry| (entry.path.clone(), entry_digest(entry))).collect();
    let pinned = BTreeMap::from([
        ("src/a".into(), "x".into()),
        ("src/b".into(), "x".into()),
        ("validation/jin/unit/r.json".into(), "x".into()),
    ]);
    for (label, digests, row_rules, expected) in [
        ("filtered", file_digests(&entries, &rules), rules.clone(), code_hash(&entries, &rules)),
        ("unfiltered", all, rules.clone(), code_hash(&entries, &rules)),
        ("pinned", pinned, CoverRules::default(), "1e8529fc8cf1a915c196ff589614a963bc09fa5c942a688f658a1f7dba110dd3".into()),
    ] {
        assert_eq!(code_hash_of_digests(&digests, &row_rules), expected, "{label}");
    }
}
