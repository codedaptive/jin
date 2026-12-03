use crate::receipt::Verdict::{Failed, Flaky, Proven};
use crate::receipt::{FailingTest, Receipt};

use super::{disputed_tests, fixture_receipt, Dispute};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

/// Names by receipt id.
type Names = &'static [(&'static str, &'static [&'static str])];

/// A row: name, the dispute's receipts, each readable list by receipt id, each readable set of skipped names by
/// receipt id, expected names.
type Row = (&'static str, Vec<Receipt>, Names, Names, &'static [&'static str]);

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

/// A flaky receipt that skipped no tests.
fn flaky(id: &str, platform: &str) -> Receipt {
    fixture_receipt(id, platform, 10, Flaky)
}

#[test]
fn disputed_tests_names_what_a_failure_failed_and_a_pass_passed() {
    let rows: [Row; 11] = [
        ("failed in one, passed in the other", vec![proven("p1", LINUX, 0), failed("f1", MAC, &["t::a"])],
            &[("p1", &["t::a", "t::b"])], &[], &[]),
        ("a failure the proven run never ran", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::a", "t::new"])],
            &[("p1", &["t::a"])], &[], &["t::a"]),
        ("skipped tests, their names unknown", vec![proven("p1", LINUX, 1), failed("f1", LINUX, &["t::a"])],
            &[("p1", &["t::a"])], &[], &[]),
        ("skipped tests, named: a skipped one is not a pass", vec![proven("p1", LINUX, 1),
            failed("f1", LINUX, &["t::a", "t::s"])], &[("p1", &["t::a", "t::s"])], &[("p1", &["t::s"])], &["t::a"]),
        ("skipped tests, fewer names than skipped", vec![proven("p1", LINUX, 2), failed("f1", LINUX, &["t::a"])],
            &[("p1", &["t::a", "t::s", "t::u"])], &[("p1", &["t::s"])], &[]),
        ("skipped tests, named, the list unreadable", vec![proven("p1", LINUX, 1), failed("f1", LINUX, &["t::a"])],
            &[], &[("p1", &["t::s"])], &[]),
        ("a list that cannot be read", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::a"])], &[], &[], &[]),
        ("two failures: each name once, sorted", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::c", "t::a"]),
            failed("f2", MAC, &["t::a", "t::b"])], &[("p1", &["t::a", "t::b", "t::c"])], &[], &["t::a", "t::c"]),
        ("the passes of every proven run", vec![proven("p1", LINUX, 0), proven("p2", MAC, 0),
            failed("f1", LINUX, &["t::a", "t::b", "t::c"])], &[("p1", &["t::a"]), ("p2", &["t::b"])], &[],
            &["t::a"]),
        ("a failed run's own list is not a pass", vec![proven("p1", LINUX, 0), failed("f1", LINUX, &["t::a"])],
            &[("p1", &["t::b"]), ("f1", &["t::a"])], &[], &[]),
        ("a flaky run's tests are passes", vec![flaky("k1", LINUX), failed("f1", LINUX, &["t::a", "t::c"])],
            &[("k1", &["t::a", "t::b"])], &[], &["t::a"]),
    ];
    for (name, receipts, lists, skips, expected) in rows {
        let of = |by_id: Names, receipt: &Receipt| -> Option<Vec<String>> {
            let (_, names) = by_id.iter().find(|(id, _)| *id == receipt.id)?;
            Some(names.iter().map(|name| (*name).to_string()).collect())
        };
        let found = disputed_tests(&Dispute { receipts }, |r| of(lists, r), |r| of(skips, r));
        assert_eq!(found, expected, "{name}");
    }
}
