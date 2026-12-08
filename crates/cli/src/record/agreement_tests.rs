use receipts::{FullReceipt, Number, Verdict};

use super::fixture_receipt::receipt;
use super::{agreement, Against};
use crate::report::PastNumber;

fn number(value: f64, unit: &str) -> Number {
    Number { name: "speed".into(), value, unit: unit.into() }
}

// The rest keeps this FullReceipt literal building when FullReceipt gains a field.
#[allow(clippy::needless_update)]
fn full(verdict: Verdict, numbers: Vec<Number>) -> FullReceipt {
    FullReceipt {
        receipt: receipt(verdict, "", 1.0, 0),
        numbers,
        reproduces: None,
        replaces: Vec::new(),
        skipped_tests: Vec::new(),
        ..Default::default()
    }
}

fn past(first: Number, second: Option<Number>) -> PastNumber {
    PastNumber { first, second }
}

/// A row: its name, the second run's receipt, what it is compared with, the tolerance, and the answer expected.
type Row = (&'static str, FullReceipt, Against, f64, (bool, Vec<PastNumber>));

#[test]
fn agreement_says_whether_the_second_run_agrees_and_which_numbers_did_not() {
    // Spec s14: |a - b| / max(|a|, 1) at most the tolerance, the same unit, a the first value.
    let fifty = || full(Verdict::Proven, vec![number(50.0, "ops")]);
    let first_hundred = || Against::Receipt(Box::new(full(Verdict::Proven, vec![number(100.0, "ops")])));
    let rows: Vec<Row> = vec![
        (
            "a receipt 100 ops, then 50 ops, at 10%: half off",
            fifty(),
            first_hundred(),
            0.1,
            (false, vec![past(number(100.0, "ops"), Some(number(50.0, "ops")))]),
        ),
        ("a receipt 100 ops, then 50 ops, at 60%", fifty(), first_hundred(), 0.6, (true, Vec::new())),
        (
            "a claim 100 ops, then 50 ops, at 10%",
            fifty(),
            Against::Claim(number(100.0, "ops")),
            0.1,
            (false, vec![past(number(100.0, "ops"), Some(number(50.0, "ops")))]),
        ),
        ("a claim 52 ops, then 50 ops, at 10%", fifty(), Against::Claim(number(52.0, "ops")), 0.1, (true, Vec::new())),
        (
            "a claim 52 km, then 50 ops: another unit",
            fifty(),
            Against::Claim(number(52.0, "km")),
            0.1,
            (false, vec![past(number(52.0, "km"), Some(number(50.0, "ops")))]),
        ),
        (
            "a receipt 100 ops, then nothing printed",
            full(Verdict::Proven, Vec::new()),
            first_hundred(),
            0.1,
            (false, vec![past(number(100.0, "ops"), None)]),
        ),
        (
            "a proven receipt, then a failed run with the same number",
            full(Verdict::Failed, vec![number(100.0, "ops")]),
            first_hundred(),
            0.1,
            (false, Vec::new()),
        ),
    ];
    for (name, second, against, tolerance, expected) in rows {
        assert_eq!(agreement(&second, &against, tolerance), expected, "{name}");
    }
}
