use crate::{changed_while, Ran};

#[test]
fn changed_while_names_the_file_and_every_test_left_with_no_next_step_of_its_own() {
    for (file, ran, expected) in [
        ("a/data", Ran::Test { id: "py:t", tests_left: &["py:t".into(), "py:u".into()] },
            "a/data changed while py:t ran; tests left: py:t, py:u (2)."),
        (".config", Ran::Test { id: "py:z/test_a.py::test_a", tests_left: &["py:z/test_a.py::test_a".into()] },
            ".config changed while py:z/test_a.py::test_a ran; tests left: py:z/test_a.py::test_a (1)."),
        ("a/data", Ran::Test { id: "py:t", tests_left: &[] },
            "a/data changed while py:t ran; how many tests are left is not yet known."),
        ("src/lib.rs", Ran::Listing { root: "a", tests_left: &["py:a/test_one.py::test_one".into()] },
            "src/lib.rs changed while Listing a ran; tests left: py:a/test_one.py::test_one (1)."),
        ("src/lib.rs", Ran::Listing { root: "a", tests_left: &[] },
            "src/lib.rs changed while a's listing was built; a is not listed, and how many tests are left is not yet known."),
    ] {
        let result = changed_while(file, ran);
        assert_eq!(result, expected, "{file} {ran:?}");
        assert!(!result.contains("Repeat the same command"), "{file} {ran:?}");
    }
}
