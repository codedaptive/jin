// codechi:test zut
use crate::listing_holds::listing_holds;
use cjin_cases::RunnerConfig;

#[test]
fn a_listing_holds_the_files_whose_own_root_it_lies_in() {
    let runner = RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["".into(), "a".into(), "a/inner".into()], program: None,
    };
    for (target, test, expected) in [
        ("", "test_top.py", true),
        ("", "a/test_one.py", false),
        ("a", "a/test_one.py", true),
        ("a/test_one.py", "a/test_one.py", true),
        ("a/test_two.py", "a/test_one.py", false),
        ("a", "ab/test_one.py", false),
        ("a/inner", "a/inner/test_one.py", true),
        ("a", "a/inner/test_one.py", false),
    ] {
        assert_eq!(listing_holds(&runner, target, test), expected, "{target} {test}");
    }
}
