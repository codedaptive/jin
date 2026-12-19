// codechi:test zut
use super::presence;
use cjin_repo::FileStates;

#[test]
fn a_path_is_present_in_the_index_or_as_a_file_on_disk() {
    let states = FileStates([
        ("a/tests/one.rs", "1"), ("a/src/value.rs", "-"), ("b/src/lib.rs", "2"), ("c/only.rs", "-"), ("s/left_out.py", "9"),
    ].map(|(f, s)| (f.to_string(), s.to_string())).into());
    let stat = |path: &str| match path {
        "a/tests/one.rs" | "b/src/lib.rs" | "i/test_ignored.py" | "g/stray.py" => "f",
        "a/tests" | "b/src" | "g" | "i" | "e" => "d",
        "u/late.py" => "unchecked",
        _ => "-",
    }.to_string();
    for (path, expected) in [
        ("a/tests/one.rs", Some(true)),
        ("a/tests/", Some(true)),
        ("a/tests", Some(true)),
        ("b/src", Some(true)),
        ("s/left_out.py", Some(true)),
        ("s/", Some(true)),
        ("i/test_ignored.py", Some(true)),
        ("g/", Some(false)),
        ("e", Some(false)),
        ("a/src/value.rs", Some(false)),
        ("a/src/", Some(false)),
        ("c/", Some(false)),
        ("never/here.py", Some(false)),
        ("a/test", Some(false)),
        ("u/late.py", None),
    ] {
        assert_eq!(presence(&states, &stat, path), expected, "{path}");
    }
}
