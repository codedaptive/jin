// codechi:test zut
use crate::place_cover::place_cover;

#[test]
fn place_cover_admits_the_files_of_the_place() {
    for (id, paths, path, expected) in [
        ("repo", vec![], "b/x.rs", true),
        ("zone:a", vec!["a"], "a/x.rs", true),
        ("zone:a", vec!["a"], "b/x.rs", false),
        ("zone:a", vec!["a"], "ab/x.rs", false),
        ("zone:a", vec!["a", "c"], "c/x.rs", true),
    ] {
        let paths: Vec<String> = paths.into_iter().map(String::from).collect();
        assert_eq!(place_cover(id, &paths)(path), expected, "{id} {paths:?} {path}");
    }
}
