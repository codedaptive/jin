// codechi:test zut
use super::*;
use cjin_rows::WT;
use cjin_runner::RunError;

#[test]
fn kept_rows_marks_edits_and_fails_closed_for_uncertain_names() {
    let pair = |first: &str, second: &str| vec![Row::new(WT, "a", first), Row::new(WT, LOST, second)];
    let inputs = pair("one", "two");
    for (label, inputs, changed, expected) in [
        ("named", inputs.clone(), vec!["a"], pair(UNCHECKED, "two")),
        ("unknown", inputs.clone(), vec!["a", "missing"], pair(UNCHECKED, UNCHECKED)),
        ("lost", inputs.clone(), vec![LOST], pair(UNCHECKED, UNCHECKED)),
        ("empty", inputs, vec![], pair("one", "two")),
        ("no inputs", vec![], vec!["a"], vec![Row::new(WT, "a", UNCHECKED)]),
    ] {
        let refused = Refused {
            error: RunError::Fatal("refused".into()), output: String::new(),
            inputs,
            changed: changed.into_iter().map(String::from).collect(),
        };
        assert_eq!(refused.kept_rows(), expected, "{label}");
    }
}
