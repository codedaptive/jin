use super::inputs_not_known;

#[test]
fn names_the_program_and_each_test() {
    for (program, ids, expected) in [
        ("tool", &["r:a/test/suite::one"][..],
            "tool (inputs not known): results cover every tracked file for r:a/test/suite::one"),
        ("tool/bin/toolbin", &["r:a/test/suite::one", "r:a/test/suite::two"][..],
            "tool/bin/toolbin (inputs not known): results cover every tracked file for r:a/test/suite::one, r:a/test/suite::two"),
    ] {
        assert_eq!(inputs_not_known(program, ids), expected, "{program}");
    }
}
