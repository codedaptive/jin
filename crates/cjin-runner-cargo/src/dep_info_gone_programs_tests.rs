// codechi:test zut
use super::dep_info_gone_programs;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[test]
fn names_only_the_harnesses_whose_dep_info_is_gone() {
    let binaries: BTreeMap<String, PathBuf> = [
        ("test/kept".to_owned(), PathBuf::from("target/debug/deps/kept-1")),
        ("test/lost".to_owned(), PathBuf::from("target/debug/deps/lost-2")),
        ("unit/lib".to_owned(), PathBuf::from("target/debug/deps/lib-3")),
    ].into();
    for (name, present, expected) in [
        ("one present, one gone", vec!["target/debug/deps/kept-1.d", "target/debug/deps/lib-3.d"], vec!["target/debug/deps/lost-2"]),
        ("all present", vec!["target/debug/deps/kept-1.d", "target/debug/deps/lost-2.d", "target/debug/deps/lib-3.d"], vec![]),
        ("two gone", vec!["target/debug/deps/kept-1.d"], vec!["target/debug/deps/lost-2", "target/debug/deps/lib-3"]),
    ] {
        let exists = |path: &Path| present.iter().any(|kept| Path::new(kept) == path);
        assert_eq!(dep_info_gone_programs(&binaries, exists), expected.iter().map(Path::new).collect::<Vec<_>>(), "{name}");
    }
}
