use crate::receipt::{DurationWord, Verdict};

use super::run_log_line;
use super::run_log_line_tests::line_receipt;
use super::run_log_line_valid;

const GOOD: &str = "2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef";

#[test]
fn run_log_line_valid_takes_the_written_form_and_refuses_others() {
    let written = [
        line_receipt(Verdict::Proven, Some("0f6707840f6707840f6707840f6707840f670784"), Some(true), DurationWord::Measured),
        line_receipt(Verdict::NoTests, None, Some(false), DurationWord::NotObserved),
    ];
    for receipt in &written {
        for not_counted in [false, true] {
            let line = run_log_line(receipt, not_counted, "0.5.8-rc.1");
            assert!(run_log_line_valid(&line), "{line}");
        }
    }
    let rows: [(&str, bool); 18] = [
        (GOOD, true),
        ("2024-02-29T12:34:56Z macos-aarch64 hung tests=uncounted wall=- cpu=- code=aaaabbbbccccdddd commit=- +edits ccjin=1.20.3+build.7 receipt=0123456789abcdef", true),
        ("2024-02-29T12:34:56.123Z macos-aarch64 hung tests=uncounted wall=- cpu=- code=aaaabbbbccccdddd commit=- +edits ccjin=1.20.3+build.7 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 not-available passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef extra=1", false),
        ("2024-02-29T12:34:56Z macos-aarch64  proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=AAAABBBBCCCCDDDD commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f67078 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f6707840 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=abababababababababababababababababababababababababababababababab ccjin=0.5.8 receipt=0123456789abcdef", true),
        ("2024-02-29 12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd +edits commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef ", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z os=x proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
        ("2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.5s cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef", false),
    ];
    for (index, (line, valid)) in rows.into_iter().enumerate() {
        assert_eq!(run_log_line_valid(line), valid, "row {index}: {line}");
    }
}
