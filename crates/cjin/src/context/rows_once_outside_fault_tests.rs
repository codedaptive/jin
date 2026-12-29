// codechi:test zit
use super::RowsOnce;
use cjin_cases::ToolFault;
use cjin_rows::RowSource;

#[test]
fn outside_fault_answers_through_rows_once() {
    let temp = tempfile::tempdir().unwrap();
    let (no_home, cause) = ToolFault::no_home("~/x");
    for (case, entries, expected) in [
        ("an unresolved ~/ entry", vec!["~/x".to_owned()], Some(no_home.error(&cause))),
        ("no outside entries", Vec::new(), None),
    ] {
        let once = RowsOnce::new(cjin_evaluator::Evaluator::new(temp.path()).with_outside(&entries, None));
        assert_eq!(once.outside_fault(), expected, "{case}");
    }
}
