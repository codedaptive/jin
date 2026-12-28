use super::{once_each, Reached};

#[test]
fn once_each_selects_one_name_per_file() {
    let cases = [
        ("two keys", [("/z", 1, "/a-key"), ("/a", 1, "/z-key")], vec!["/a", "/z"]),
        ("fewest links", [("/a/b", 2, "/x"), ("/long", 1, "/x")], vec!["/long"]),
        ("shortest in bytes", [("/aéé", 1, "/x"), ("/zzzz", 1, "/x")], vec!["/zzzz"]),
        ("first by bytes", [("/a/b", 1, "/x"), ("/a-b", 1, "/x")], vec!["/a-b"]),
    ];
    for (label, paths, expected) in cases {
        let candidates = paths.map(|(name, links, key)| Reached { name: name.into(), links, key: key.into() });
        assert_eq!(once_each(candidates.clone()), expected, "{label}");
        assert_eq!(once_each(candidates.into_iter().rev()), expected, "{label} in reverse");
    }
}
