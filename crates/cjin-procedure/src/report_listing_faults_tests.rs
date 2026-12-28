use crate::report_listing_faults::report_listing_faults;
use cjin_discovery::Refused;
use cjin_report::Report;
use cjin_runner::MetFault;
use std::time::Instant;

fn check_report_listing_faults(lines: &[(&str, &str)], first: Option<&str>, expected_first: &str, expected: &[&str]) {
    let mut report = Report { unkept_line: first.map(str::to_owned), ..Default::default() };
    let refused = Refused {
        unkept: lines.iter().map(|(root, line)| (root.to_string(), line.to_string(), Vec::new())).collect(),
        met_faults: vec![MetFault::new("cargo", "build", "wait failed", "wait-error", Instant::now())],
        ..Default::default()
    };
    report_listing_faults(&mut report, &refused);
    assert_eq!(report.unkept_line.as_deref(), Some(expected_first));
    assert_eq!(report.findings, expected);
}

macro_rules! rows {
    ($($name:ident: ($lines:expr, $first:expr, $expected_first:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_report_listing_faults($lines, $first, $expected_first, $expected); })+
    };
}

rows! {
    one_unkept: (&[("py:a", "a listing changed")], None, "a listing changed",
        &["a listing changed", "cargo: build: wait failed"]),
    multiple_unkept: (&[("py:a", "a listing changed"), ("py:b", "b listing changed")], None, "a listing changed",
        &["a listing changed", "b listing changed", "cargo: build: wait failed"]),
    prior_unkept: (&[("py:a", "a listing changed")], Some("earlier listing changed"), "earlier listing changed",
        &["a listing changed", "cargo: build: wait failed"]),
    duplicate_unkept: (&[("py:a", "a listing changed"), ("py:b", "a listing changed")], None, "a listing changed",
        &["a listing changed", "cargo: build: wait failed"]),
}
