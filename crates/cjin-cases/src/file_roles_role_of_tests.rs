// codechi:test zut
use crate::{FileRole::{ProductWithTests, TestFile}, FileRoles};

#[test]
fn role_of_combines_the_file_and_enclosing_folders() {
    let mut failed = Vec::new();
    for (label, entries, file, expected) in [
        ("test folder", vec![("a/b/", TestFile)], "a/b/c.swift", Some(TestFile)),
        ("test folder beats product file", vec![("a/b/", TestFile), ("a/b/c.swift", ProductWithTests)], "a/b/c.swift", Some(TestFile)),
        ("test ancestor beats product folder", vec![("a/", TestFile), ("a/b/", ProductWithTests)], "a/b/c.swift", Some(TestFile)),
        ("test file beats product folder", vec![("a/b/", ProductWithTests), ("a/b/c.swift", TestFile)], "a/b/c.swift", Some(TestFile)),
        ("all product roles", vec![("a/", ProductWithTests), ("a/b/c.swift", ProductWithTests)], "a/b/c.swift", Some(ProductWithTests)),
        ("outside", vec![("a/b/", TestFile)], "other/c.swift", None),
        ("file key is not prefix", vec![("a/b", TestFile)], "a/bc.swift", None),
        ("file key is not folder", vec![("a/b", TestFile)], "a/b/c.swift", None),
        ("folder boundary", vec![("a/b/", TestFile)], "a/bc.swift", None),
    ] {
        let roles = FileRoles(entries.into_iter().map(|(path, role)| (path.into(), role)).collect());
        let actual = roles.role_of(file);
        if actual != expected {
            failed.push((label, actual, expected));
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
