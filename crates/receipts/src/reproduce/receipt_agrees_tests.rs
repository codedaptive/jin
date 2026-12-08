use super::receipt_agrees;
use crate::directory::test_receipt;
use crate::receipt::{FullReceipt, Number, Verdict};

fn full(verdict: Verdict, numbers: &[(&str, f64)]) -> FullReceipt {
    FullReceipt {
        receipt: test_receipt("unit", "linux-x86_64", 1000, verdict, &[]).0.receipt,
        numbers: numbers
            .iter()
            .map(|(name, value)| Number { name: (*name).into(), value: *value, unit: "ms".into() })
            .collect(),
        reproduces: None,
        replaces: vec![],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    }
}

#[test]
fn it_agrees_on_the_verdict_and_every_first_number() {
    let rows = [
        ("same verdict, no numbers", full(Verdict::Proven, &[]), full(Verdict::Proven, &[]), true),
        (
            "same verdict, numbers within; extra second number ignored",
            full(Verdict::Proven, &[("a", 10.0), ("b", 100.0)]),
            full(Verdict::Proven, &[("b", 95.0), ("a", 10.5), ("c", 1.0)]),
            true,
        ),
        (
            "one number past: 2 / 10",
            full(Verdict::Proven, &[("a", 10.0), ("b", 100.0)]),
            full(Verdict::Proven, &[("a", 12.0), ("b", 100.0)]),
            false,
        ),
        (
            "a first number missing in second",
            full(Verdict::Failed, &[("a", 10.0), ("b", 100.0)]),
            full(Verdict::Failed, &[("a", 10.0)]),
            false,
        ),
        ("verdict differs", full(Verdict::Proven, &[]), full(Verdict::Failed, &[]), false),
    ];
    for (case, first, second, agrees) in rows {
        assert_eq!(receipt_agrees(&first, &second, 0.1), agrees, "{case}");
    }
}
