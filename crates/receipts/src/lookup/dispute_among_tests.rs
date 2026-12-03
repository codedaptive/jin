use crate::receipt::Verdict::{Broken, Failed, Flaky, Hung, Proven};
use crate::receipt::StoredReceipt;

use super::{dispute_among, fixture_stored as at};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";
const WINDOWS: &str = "windows-x86_64";

/// A row: name, receipts, expected disputed ids oldest first, or None.
type Row = (&'static str, Vec<StoredReceipt>, Option<&'static [&'static str]>);

fn store_only(mut stored: StoredReceipt) -> StoredReceipt {
    stored.in_directory = false;
    stored
}

#[test]
fn dispute_among_finds_a_pass_and_a_failure_in_the_directory() {
    let rows: [Row; 12] = [
        ("no receipts", vec![], None),
        ("a pass and a failure on one platform", vec![at("a1", LINUX, 20, Proven), at("a2", LINUX, 10, Failed)],
            Some(&["a2", "a1"])),
        ("a pass and a failure on platforms that differ", vec![at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Failed)],
            None),
        ("passes alone", vec![at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Proven)], None),
        ("failures alone", vec![at("a1", LINUX, 10, Failed), at("a2", MAC, 20, Failed)], None),
        ("broken or hung beside a pass", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Broken),
            at("a3", MAC, 30, Hung)], None),
        ("a failure in the store alone", vec![at("a1", LINUX, 10, Proven), store_only(at("a2", LINUX, 20, Failed))],
            None),
        ("a pass in the store alone", vec![store_only(at("a1", LINUX, 10, Proven)), at("a2", MAC, 20, Failed)], None),
        ("only receipts of a disputed platform", vec![at("a5", MAC, 50, Proven),
            at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Failed), at("a3", WINDOWS, 30, Broken),
            at("a4", WINDOWS, 40, Proven)], Some(&["a2", "a5"])),
        ("a flaky and a failure on one platform", vec![at("a2", LINUX, 20, Failed), at("a1", LINUX, 10, Flaky)],
            Some(&["a1", "a2"])),
        ("a flaky and a proven on one platform", vec![at("a1", LINUX, 10, Flaky), at("a2", LINUX, 20, Proven)], None),
        ("a flaky and a failure on platforms that differ", vec![at("a1", LINUX, 10, Flaky), at("a2", MAC, 20, Failed)],
            None),
    ];
    for (name, stored, expected) in rows {
        let got = dispute_among(&stored)
            .map(|dispute| dispute.receipts.into_iter().map(|receipt| receipt.id).collect::<Vec<_>>());
        assert_eq!(got, expected.map(|ids| ids.iter().map(|id| (*id).to_string()).collect()), "{name}");
    }
}
