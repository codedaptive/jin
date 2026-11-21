use std::collections::BTreeMap;

use crate::receipt::Verdict::{Failed, Proven};
use crate::receipt::{FailingTest, Receipt};

use super::{disputed_tests, fixture_receipt, Dispute};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

/// A row: name, the dispute's receipts, each readable list by receipt id, expected names.
type Row = (&'static str, Vec<Receipt>, &'static [(&'static str, &'static [&'static str])], &'static [&'static str]);

/// A failed receipt whose failures name `tests`.
fn failed(id: &str, platform: &str, tests: &[&str]) -> Receipt {
    let mut receipt = fixture_receipt(id, platform, 20, Failed);
    receipt.tests.failures = tests
        .iter()
        .map(|name| FailingTest { name: (*name).into(), place: "src/lib.rs:1".into(), message: "failed".into() })
        .collect();
    receipt
}

/// A proven receipt that reported `skipped` skipped tests.
fn proven(id: &str, platform: &str, skipped: u64) -> Receipt {
    let mut receipt = fixture_receipt(id, platform, 10, Proven);
    receipt.tests.skipped = skipped;
    receipt
}

#[test]
fn disputed_tests_names_what_a_failure_failed_and_a_pass_passed() {
    let rows: [Row; 7] = [
        ("failed in one, passed in the other", vec![proven("p1", LINUX, 0), failed("f1", MAC, &["t::a"])],
            &[("p1", &["t::a", "t::b"])], &["t::a"]),
        ("a failure the proven run never ran", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::a", "t::new"])],
            &[("p1", &["t::a"])], &["t::a"]),
        ("a proven run that skipped tests", vec![proven("p1", LINUX, 1), failed("f1", LINUX, &["t::a"])],
            &[("p1", &["t::a"])], &[]),
        ("a list that cannot be read", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::a"])], &[], &[]),
        ("two failures: each name once, sorted", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::c", "t::a"]),
            failed("f2", MAC, &["t::a", "t::b"])], &[("p1", &["t::a", "t::b", "t::c"])], &["t::a", "t::b", "t::c"]),
        ("the passes of every proven run", vec![proven("p1", LINUX, 0), proven("p2", MAC, 0),
            failed("f1", LINUX, &["t::a", "t::b", "t::c"])], &[("p1", &["t::a"]), ("p2", &["t::b"])], &["t::a", "t::b"]),
        ("a failed run's own list is not a pass", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::a"])],
            &[("p1", &["t::b"]), ("f1", &["t::a"])], &[]),
    ];
    for (name, receipts, lists, expected) in rows {
        let lists: BTreeMap<&str, &[&str]> = lists.iter().copied().collect();
        let ran = |receipt: &Receipt| {
            lists.get(receipt.id.as_str()).map(|names| names.iter().map(|name| (*name).to_string()).collect())
        };
        assert_eq!(disputed_tests(&Dispute { receipts }, ran), expected, "{name}");
    }
}
