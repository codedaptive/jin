use crate::proof::dispute_not_counted;
use receipts::{CheckPart, Dispute, Receipt, TestsPart};

#[test]
fn dispute_not_counted_checks_every_receipt() {
    let command_zero = Receipt {
        check: CheckPart { kind: "command".into(), ..Default::default() },
        ..Default::default()
    };
    let command_counted = Receipt {
        tests: TestsPart { passed: 1, ..Default::default() },
        ..command_zero.clone()
    };
    let rows = [
        ("all not counted", vec![command_zero.clone(), command_zero.clone()], true),
        ("one of two not counted", vec![command_counted.clone(), command_zero], true),
        ("all counted", vec![command_counted.clone(), command_counted], false),
    ];
    let mut failures = Vec::new();
    for (name, receipts, expected) in rows {
        let got = dispute_not_counted(&Dispute { receipts });
        if got != expected {
            failures.push(format!("{name}: got {got}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
