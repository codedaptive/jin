// codechi:test zut
use super::lists_file;

#[test]
fn lists_file_links_a_file_only_through_a_listed_id_association() {
    let child = "tests/module/child.rs";
    for (case, tests, test_files, file, expected) in [
        ("nothing listed", &[][..], &[("a", "tests/a.py")][..], "tests/a.py", false),
        ("exact file", &["a"][..], &[("a", "tests/a.py")][..], "tests/a.py", true),
        ("another file", &["a"][..], &[("a", "tests/b.py")][..], "tests/a.py", false),
        ("part of a name", &["a"][..], &[("a", "tests/a.py")][..], "a.py", false),
        ("unlisted id", &["a"][..], &[("b", "tests/a.py")][..], "tests/a.py", false),
        ("one of several", &["b", "a"][..], &[("b", "tests/b.py"), ("a", "tests/a.py")][..], "tests/a.py", true),
        ("id names a file but has no association", &["py:tests/a.py::test_a"][..], &[][..], "tests/a.py", false),
        ("cargo id has no association", &["cargo:pkg/test/a::one"][..], &[][..], "pkg/tests/a.rs", false),
        ("directory prefix", &["a"][..], &[("a", "tests/module/")][..], child, true),
        ("sibling directory", &["a"][..], &[("a", "tests/module/")][..], "tests/module_other/child.rs", false),
        ("prefix without a slash", &["a"][..], &[("a", "tests/module")][..], child, false),
    ] {
        let tests: Vec<String> = tests.iter().map(|id| id.to_string()).collect();
        let test_files: Vec<(String, String)> =
            test_files.iter().map(|(id, path)| (id.to_string(), path.to_string())).collect();
        assert_eq!(lists_file(&tests, &test_files, file), expected, "{case}");
    }
}
