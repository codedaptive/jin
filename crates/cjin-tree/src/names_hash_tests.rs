// codechi:test zut
use super::names_hash;

#[test]
fn names_hash_distinguishes_names_and_link_targets() {
    let a = ("a", None);
    let b = ("b", None);
    let link = ("a", Some("t"));
    assert_eq!(names_hash([]), "names:e3b0c44298fc1c149afbf4c8");
    for (label, left, right, equal) in [
        ("order", vec![a, b], vec![b, a], true),
        ("boundaries", vec![("ab", None)], vec![a, b], false),
        ("link", vec![a], vec![link], false),
        ("target", vec![link], vec![("a", Some("u"))], false),
        ("empty name", vec![], vec![("", None)], false),
    ] {
        let hash = names_hash(left);
        assert!(hash.starts_with("names:") && hash.len() == 30, "{label}: {hash}");
        assert_eq!(hash == names_hash(right), equal, "{label}");
    }
}
