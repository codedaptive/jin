use cjin_receipt::{HeldTest, Receipt};

fn held(test: &str, result: &str, outcome: &str) -> HeldTest {
    HeldTest { test: test.into(), result: result.into(), outcome: outcome.into() }
}

#[test]
fn pass_requires_every_test_and_child() {
    for (test, child, expected) in [
        ("pass", "pass", "pass"), ("fail", "pass", "fail"),
        ("error", "pass", "fail"), ("pass", "fail", "fail"),
    ] {
        let receipt = Receipt::new(
            "repo".into(), "zut".into(), "h".into(),
            vec![held("a", "1", "pass"), held("b", "2", test)],
            vec![("x".into(), "pass".into()), ("y".into(), child.into())],
        );
        assert_eq!(receipt.outcome, expected, "{test}, {child}");
        assert_eq!(receipt.children, ["x", "y"]);
    }
}

#[test]
fn receipt_id_is_canonical() {
    let mut receipt = Receipt::new(
        "repo".into(), "zut".into(), "h".into(),
        vec![held("a", "1", "pass"), held("b", "2", "pass")],
        vec![("x".into(), "pass".into()), ("y".into(), "pass".into())],
    );
    let expected = "6ab0193656ae2f240e746aecac40bc660849059b5021d849cc8b3baa9c4f21a5";
    for _ in 0..2 {
        for _ in 0..2 {
            assert_eq!(receipt.id(), expected);
            receipt.tests.reverse();
        }
        receipt.children.reverse();
    }
    receipt.tests[0].result = "other".into();
    assert_ne!(receipt.id(), expected);
}
