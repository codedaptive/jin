// codechi:test zut
use crate::file_present::file_present;
use cjin_repo::FileStates;

#[test]
fn a_path_is_present_in_the_index_or_on_disk_as_a_file_or_a_folder_holding_one() {
    let states = FileStates([
        ("a/tests/one.rs", "1"), ("a/src/value.rs", "-"), ("b/src/lib.rs", "2"), ("c/only.rs", "-"), ("s/left_out.py", "9"),
    ].map(|(f, s)| (f.to_string(), s.to_string())).into());
    let disk = ["a/tests/one.rs", "a/tests", "b/src/lib.rs", "b/src", "b", "i/test_ignored.py", "i", "g"];
    let on_disk = |path: &str| disk.contains(&path);
    for (path, expected) in [
        ("a/tests/one.rs", true),
        ("a/tests/", true),
        ("a/tests", true),
        ("b/src", true),
        ("s/left_out.py", true),
        ("s/", true),
        ("i/test_ignored.py", true),
        ("g/", true),
        ("a/src/value.rs", false),
        ("a/src/", false),
        ("c/", false),
        ("never/here.py", false),
        ("a/test", false),
    ] {
        assert_eq!(file_present(&states, &on_disk, path), expected, "{path}");
    }
}
