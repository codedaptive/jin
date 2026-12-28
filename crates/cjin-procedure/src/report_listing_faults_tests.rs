// codechi:test zut
use crate::report_listing_faults::report_listing_faults;
use cjin_discovery::Refused;
use cjin_report::Report;
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

fn check_report_listing_faults(
    lines: &[(&str, &str)], first: Option<&str>, expected_first: &str,
    faults: &[(&str, &str, &str, &str, u64)], expected: &[&str],
) {
    let mut report = Report { unkept_line: first.map(str::to_owned), ..Default::default() };
    let base = Instant::now();
    let refused = Refused {
        unkept: lines.iter().map(|(root, line)| (root.to_string(), line.to_string(), Vec::new())).collect(),
        met_faults: faults.iter().map(|(tool, command, cause, reason, seconds)| {
            MetFault::new(tool, command, cause, reason, base + Duration::from_secs(*seconds))
        }).collect(),
        ..Default::default()
    };
    report_listing_faults(&mut report, &refused, false);
    assert_eq!(report.unkept_line.as_deref(), Some(expected_first));
    assert_eq!(report.findings, expected);
}

macro_rules! rows {
    ($($name:ident: ($lines:expr, $first:expr, $expected_first:expr, $faults:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_report_listing_faults($lines, $first, $expected_first, $faults, $expected); })+
    };
}

rows! {
    one_unkept: (&[("py:a", "a listing changed")], None, "a listing changed",
        &[("cargo", "build", "wait failed", "wait-error", 0)],
        &["a listing changed", "cargo: build: wait failed"]),
    multiple_unkept: (&[("py:a", "a listing changed"), ("py:b", "b listing changed")], None, "a listing changed",
        &[("cargo", "build", "wait failed", "wait-error", 0)],
        &["a listing changed", "b listing changed", "cargo: build: wait failed"]),
    prior_unkept: (&[("py:a", "a listing changed")], Some("earlier listing changed"), "earlier listing changed",
        &[("cargo", "build", "wait failed", "wait-error", 0)],
        &["a listing changed", "cargo: build: wait failed"]),
    duplicate_unkept: (&[("py:a", "a listing changed"), ("py:b", "a listing changed")], None, "a listing changed",
        &[("cargo", "build", "wait failed", "wait-error", 0)],
        &["a listing changed", "cargo: build: wait failed"]),
    later_met_first: (&[("py:a", "a listing changed")], None, "a listing changed",
        &[("cargo", "build", "late", "tool-failed", 1), ("cargo", "test", "early", "wait-error", 0)],
        &["a listing changed", "cargo: test: early", "cargo: build: late"]),
}

#[test]
fn went_around_named_with_met_faults() {
    let mut report = Report::default();
    let base = Instant::now();
    let refused = Refused {
        unkept: vec![("py:a".into(), "a listing changed".into(), Vec::new())],
        met_faults: vec![MetFault::new("cargo", "build", "late", "tool-failed", base + Duration::from_secs(1))],
        went_around: vec![MetFault::new("pytest", "list", "wait failed", "wait-error", base)],
        ..Default::default()
    };
    report_listing_faults(&mut report, &refused, false);
    assert_eq!(report.findings, ["a listing changed", "pytest: list: wait failed", "cargo: build: late"]);
    let reasons: Vec<_> = report.faults.iter().map(|fault| (fault.reason.as_str(), report.is_late(&fault.reason))).collect();
    assert_eq!(reasons, [("tool-failed", false), ("wait-error", true)]);
    assert_eq!(report.late_faults.first().map(|late| late.met), Some(base));
}

#[test]
fn went_around_and_met_fault_with_one_cause_both_kept() {
    let mut report = Report::default();
    let base = Instant::now();
    let refused = Refused {
        unkept: vec![("py:a".into(), "a listing changed".into(), Vec::new())],
        met_faults: vec![MetFault::new("pytest", "list", "wait failed", "wait-error", base + Duration::from_secs(1))],
        went_around: vec![MetFault::new("pytest", "list", "wait failed", "wait-error", base)],
        ..Default::default()
    };
    report_listing_faults(&mut report, &refused, false);
    assert_eq!(report.findings, ["a listing changed", "pytest: list: wait failed"]);
    let reasons: Vec<_> = report.faults.iter().map(|fault| (fault.reason.as_str(), report.is_late(&fault.reason))).collect();
    assert_eq!(reasons, [("wait-error", false)]);
    assert!(report.faults_outrank());
}
