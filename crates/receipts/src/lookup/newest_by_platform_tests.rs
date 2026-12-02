use crate::receipt::Verdict;

use super::{fixture_stored, newest_by_platform};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn newest_by_platform_keeps_the_last_started_attempt_of_each_platform() {
    let rows = [
        ("no receipts", vec![], vec![]),
        (
            "a newer broken run is kept over an older pass",
            vec![("a1", LINUX, 10, Verdict::Proven), ("a2", LINUX, 20, Verdict::Broken)],
            vec![(LINUX, "a2")],
        ),
        (
            "equal start: the larger id, given first",
            vec![("b2", LINUX, 10, Verdict::Hung), ("a1", LINUX, 10, Verdict::Proven)],
            vec![(LINUX, "b2")],
        ),
        (
            "equal start: the larger id, given last",
            vec![("a1", LINUX, 10, Verdict::Proven), ("b2", LINUX, 10, Verdict::Hung)],
            vec![(LINUX, "b2")],
        ),
        (
            "one per platform",
            vec![
                ("a1", MAC, 30, Verdict::Failed),
                ("a2", LINUX, 10, Verdict::Proven),
                ("a3", MAC, 20, Verdict::Proven),
            ],
            vec![(LINUX, "a2"), (MAC, "a1")],
        ),
    ];
    for (name, receipts, expected) in rows {
        let stored: Vec<_> =
            receipts.into_iter().map(|(id, os, ms, verdict)| fixture_stored(id, os, ms, verdict)).collect();
        let got: Vec<_> =
            newest_by_platform(&stored).into_iter().map(|(platform, s)| (platform, s.receipt.id.as_str())).collect();
        assert_eq!(got, expected, "{name}");
    }
}
