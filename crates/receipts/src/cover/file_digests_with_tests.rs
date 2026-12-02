use super::{file_digests_with, CoverEntry, CoverRules, EntryContent};

#[test]
fn each_covered_path_maps_to_the_digest_given() {
    let entry = CoverEntry { path: "src/a".into(), content: EntryContent::File { executable: false, bytes: b"abc".to_vec() } };
    let digests = file_digests_with(&[&entry], &CoverRules::default(), &|entry| format!("d:{}", entry.path));
    let listed: Vec<(&str, &str)> = digests.iter().map(|(p, d)| (p.as_str(), d.as_str())).collect();
    assert_eq!(listed, [("src/a", "d:src/a")]);
}
