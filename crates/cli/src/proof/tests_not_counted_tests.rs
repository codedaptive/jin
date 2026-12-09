use receipts::{CheckPart, Receipt, TestsPart};

use super::tests_not_counted;

#[test]
fn tests_not_counted_distinguishes_command_zero_from_counts_and_other_kinds() {
    for (kind, passed, failed, skipped, expected) in [
        ("command", 0, 0, 0, true),
        ("command", 1, 0, 0, false),
        ("command", 0, 1, 0, false),
        ("command", 0, 0, 1, false),
        ("test", 0, 0, 0, false),
        ("measure", 0, 0, 0, false),
    ] {
        let r = Receipt {
            check: CheckPart { kind: kind.into(), ..Default::default() },
            tests: TestsPart { passed, failed, skipped, ..Default::default() },
            ..Default::default()
        };
        assert_eq!(tests_not_counted(&r), expected, "{kind} {passed}/{failed}/{skipped}");
    }
}
