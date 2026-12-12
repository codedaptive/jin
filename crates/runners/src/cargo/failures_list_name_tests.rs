use super::failures_list_name::failures_list_name;

#[test]
fn reads_names_only_in_the_indented_failures_list() {
    let rows = [
        (
            "panic blocks then names",
            "running 2 tests
test tests::a ... FAILED
test tests::b ... FAILED

failures:

---- tests::a stdout ----
thread 'tests::a' panicked at src/lib.rs:3:5:
boom

---- tests::b stdout ----
thread 'tests::b' panicked at src/lib.rs:8:5:
boom

failures:
    tests::a
    tests::b

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out",
            vec!["tests::a", "tests::b"],
        ),
        ("panic only", "failures:\n\n---- tests::a stdout ----\n    boom", vec![]),
        ("multiple words", "failures:\n    two words\n    tests::a", vec![]),
        ("outside list", "    tests::a", vec![]),
        ("blank ends list", "failures:\n\n    tests::a", vec![]),
        ("unindented ends list", "failures:\ntests::a\n    tests::b", vec![]),
    ];
    for (label, text, expected) in rows {
        let mut in_list = false;
        let names: Vec<_> = text.lines().filter_map(|line| failures_list_name(line, &mut in_list)).collect();
        assert_eq!(names, expected, "{label}");
    }
}
