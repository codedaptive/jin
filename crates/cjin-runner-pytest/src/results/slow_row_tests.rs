use super::*;

#[test]
fn slow_row_marks_only_the_named_node() {
    let test = TestRun {
        reason: Some(Reason::Reported), outcome: "pass".into(), why: String::new(),
        output: "trace\ntest is slow\n\n".into(), duration_ms: 30_000, input_gap: 0,
        leftovers: vec![], rows: vec![], group: None, untracked: vec![],
    };
    let slow = TestRun {
        reason: Some(Reason::Limit), outcome: "error".into(), why: "test is slow".into(), ..test.clone()
    };
    for (node, stop, expected) in [
        ("a", Some("slow\na"), &slow),
        ("b", Some("slow\na"), &test),
        ("a", None, &test),
        ("a", Some("bound"), &test),
        ("a", Some("slow\nother"), &test),
    ] {
        assert_eq!(&slow_row(test.clone(), node, stop), expected, "{node} {stop:?}");
    }
}
