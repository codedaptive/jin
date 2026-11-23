use crate::receipt::Verdict::{Broken, Failed, Proven};

use super::{dispute_among, fixture_stored as at, newest_by_platform, undisputed_failure};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";
const WINDOWS: &str = "windows-x86_64";

#[test]
fn undisputed_failure_passes_over_disputing_platforms() {
    // Each row: name, receipts, expected id.
    let rows = [
        ("no receipts", vec![], None),
        ("a newest pass is no failure", vec![at("a1", LINUX, 10, Proven)], None),
        ("an older failure hidden by a newer broken", vec![at("a1", LINUX, 10, Failed), at("a2", LINUX, 20, Broken)],
            None),
        ("the latest-started of two failures", vec![at("a1", LINUX, 20, Failed), at("a2", MAC, 10, Failed)],
            Some("a1")),
        ("a disputing platform's failure is passed over",
            vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed)], None),
        ("a newer disputed failure leaves another platform's",
            vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 40, Failed), at("a3", MAC, 30, Failed),
                at("a4", WINDOWS, 20, Failed)], Some("a3")),
    ];
    for (name, stored, expected) in rows {
        let newest = newest_by_platform(&stored);
        let dispute = dispute_among(&stored);
        let got = undisputed_failure(&newest, dispute.as_ref()).map(|stored| stored.receipt.id.as_str());
        assert_eq!(got, expected, "{name}");
    }
}
