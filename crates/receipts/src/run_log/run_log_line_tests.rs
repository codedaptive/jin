use crate::receipt::{
    CodePart, DurationWord, Durations, Outcome, Receipt, TestsPart, TimePart, Verdict,
};

use super::run_log_line;

pub(super) fn line_receipt(verdict: Verdict, commit: Option<&str>, clean: Option<bool>, wall: DurationWord) -> Receipt {
    Receipt {
        id: "0123456789abcdef".into(),
        platform: "macos-aarch64".into(),
        code: CodePart {
            before: "aaaabbbbccccddddeeeeffff00001111".into(),
            commit: commit.map(str::to_owned),
            clean,
            ..Default::default()
        },
        outcome: Outcome { verdict, ..Default::default() },
        tests: TestsPart { passed: 12, failed: 1, skipped: 3, ..Default::default() },
        time: TimePart { started_ms: 1_709_210_096_789, wall_seconds: 2.5, cpu_seconds: 1.23456, ..Default::default() },
        durations: Some(Durations { wall, cpu: DurationWord::Measured, build: DurationWord::NotObserved }),
        ..Default::default()
    }
}

#[test]
fn a_receipt_becomes_one_run_log_line() {
    let commit = "0f6707840f6707840f6707840f6707840f670784";
    let rows: [(Receipt, bool, &str); 6] = [
        (
            line_receipt(Verdict::Proven, Some(commit), Some(true), DurationWord::Measured),
            false,
            "2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef",
        ),
        (
            line_receipt(Verdict::Failed, Some(commit), Some(true), DurationWord::Measured),
            true,
            "2024-02-29T12:34:56Z macos-aarch64 failed tests=uncounted wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef",
        ),
        (
            line_receipt(Verdict::Proven, Some(commit), Some(true), DurationWord::NotObserved),
            false,
            "2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=- cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef",
        ),
        (
            line_receipt(Verdict::Proven, None, None, DurationWord::Measured),
            false,
            "2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=- ccjin=0.5.8 receipt=0123456789abcdef",
        ),
        (
            line_receipt(Verdict::Proven, Some(commit), Some(false), DurationWord::Measured),
            false,
            "2024-02-29T12:34:56Z macos-aarch64 proven passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 +edits ccjin=0.5.8 receipt=0123456789abcdef",
        ),
        (
            line_receipt(Verdict::NoTests, Some(commit), Some(true), DurationWord::Measured),
            false,
            "2024-02-29T12:34:56Z macos-aarch64 no-tests passed=12 failed=1 skipped=3 wall=2.500 cpu=1.235 code=aaaabbbbccccdddd commit=0f6707840f6707840f6707840f6707840f670784 ccjin=0.5.8 receipt=0123456789abcdef",
        ),
    ];
    for (index, (receipt, not_counted, expected)) in rows.into_iter().enumerate() {
        assert_eq!(run_log_line(&receipt, not_counted, "0.5.8"), expected, "row {index}");
    }
}
