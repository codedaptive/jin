// codechi:test zut
use super::*;
use cjin_rows::WT;
use cjin_runner::RunError;

#[test]
fn kept_rows_marks_edits_and_fails_closed_for_uncertain_names() {
    for (label, changed, first, second) in [
        ("named", vec!["a"], UNCHECKED, "two"),
        ("unknown", vec!["a", "missing"], UNCHECKED, UNCHECKED),
        ("lost", vec![LOST], UNCHECKED, UNCHECKED),
        ("empty", vec![], "one", "two"),
    ] {
        let refused = Refused {
            error: RunError::Fatal("refused".into()), output: String::new(),
            inputs: vec![Row::new(WT, "a", "one"), Row::new(WT, LOST, "two")],
            changed: changed.into_iter().map(String::from).collect(),
        };
        assert_eq!(refused.kept_rows(), [Row::new(WT, "a", first), Row::new(WT, LOST, second)], "{label}");
    }
}
