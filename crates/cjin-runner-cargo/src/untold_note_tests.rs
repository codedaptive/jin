// codechi:test zut
use super::untold_note;
use cjin_cases::{RunnerConfig, TestCase};
use std::path::Path;

#[test]
fn untold_note_names_the_program_and_covered_cases_in_order() {
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let one = TestCase::parse("r:a/test/suite::one", &config).unwrap();
    let two = TestCase::parse("r:a/test/suite::two", &config).unwrap();
    for (cases, expected) in [
        (vec![&one], "a/bin/tool (inputs not known): results cover every tracked file for r:a/test/suite::one"),
        (vec![&two, &one], "a/bin/tool (inputs not known): results cover every tracked file for r:a/test/suite::two, r:a/test/suite::one"),
    ] {
        assert_eq!(untold_note(&[Path::new("a/bin/tool")], &cases), expected);
    }
}
