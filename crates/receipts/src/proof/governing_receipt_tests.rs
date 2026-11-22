use super::{fixture_receipt, governing_receipt};
use crate::key::ReceiptKey;
use crate::receipt::{Receipt, Verdict};

fn key(code: &str) -> ReceiptKey {
    ReceiptKey { code: code.into(), definition: "ab12".into() }
}

#[test]
fn governing_receipt_rows() {
    let r = |code: &str, platform: &str, started: u64, verdict: Verdict| -> Receipt {
        fixture_receipt("unit", code, platform, started, verdict)
    };
    // (case, receipts, key, the id expected to govern)
    let rows: Vec<(&str, Vec<Receipt>, ReceiptKey, Option<&str>)> = vec![
        ("one proven", vec![r("c0de", "linux", 100, Verdict::Proven)], key("c0de"), Some("unit-linux-100")),
        (
            "an answer wins over a newer broken on another platform",
            vec![r("c0de", "linux", 100, Verdict::Proven), r("c0de", "macos", 200, Verdict::Broken)],
            key("c0de"),
            Some("unit-linux-100"),
        ),
        (
            "a newer broken on the same platform hides the pass and shows",
            vec![r("c0de", "linux", 100, Verdict::Proven), r("c0de", "linux", 200, Verdict::Broken)],
            key("c0de"),
            Some("unit-linux-200"),
        ),
        ("a matching broken alone shows", vec![r("c0de", "linux", 100, Verdict::Broken)], key("c0de"), Some("unit-linux-100")),
        (
            "the newest of two non-answering verdicts",
            vec![r("c0de", "linux", 300, Verdict::Hung), r("c0de", "macos", 200, Verdict::Broken)],
            key("c0de"),
            Some("unit-linux-300"),
        ),
        (
            "equal start: the larger id",
            vec![r("c0de", "linux", 100, Verdict::Broken), r("c0de", "macos", 100, Verdict::Hung)],
            key("c0de"),
            Some("unit-macos-100"),
        ),
        (
            "a pass and a failure on one platform: none governs",
            vec![r("c0de", "linux", 100, Verdict::Proven), r("c0de", "linux", 200, Verdict::Failed)],
            key("c0de"),
            None,
        ),
        (
            "a pass on linux and a failure on macos: none governs",
            vec![r("c0de", "linux", 100, Verdict::Proven), r("c0de", "macos", 200, Verdict::Failed)],
            key("c0de"),
            None,
        ),
        ("not available never shows", vec![r("c0de", "linux", 100, Verdict::NotAvailable)], key("c0de"), None),
        ("another key gives none", vec![r("c0de", "linux", 100, Verdict::Proven)], key("beef"), None),
        ("no receipts", Vec::new(), key("c0de"), None),
    ];
    for (case, receipts, key, expected) in rows {
        let governing = governing_receipt(&receipts, &key);
        assert_eq!(governing.as_ref().map(|receipt| receipt.id.as_str()), expected, "{case}");
    }
}
