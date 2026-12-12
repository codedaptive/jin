use super::{fixture_receipt, governing_receipt};
use crate::key::ReceiptKey;
use crate::lookup::Narrowing;
use crate::receipt::{Reach, Receipt, Verdict};

fn key(code: &str) -> ReceiptKey {
    ReceiptKey { code: code.into(), definition: "ab12".into() }
}

/// A row under the check's rules: case, receipts, named platforms, fresh, the (id, platform) expected to govern.
type RuledRow = (&'static str, Vec<Receipt>, Vec<&'static str>, bool, Option<(&'static str, &'static str)>);

#[test]
fn governing_receipt_rows() {
    let r = |code: &str, platform: &str, started: u64, verdict: Verdict| -> Receipt {
        fixture_receipt("unit", code, platform, started, verdict)
    };
    let reach = |code: &str, platform: &str, started: u64, verdict: Verdict| -> Receipt {
        let mut receipt = r(code, platform, started, verdict);
        receipt.selection = "reach".into();
        receipt.reach =
            Some(Reach {
                base: "b45e".into(),
                tests: vec!["tests/a.rs".into()],
                base_receipt: serde_json::json!({}),
                completeness: Vec::new(),
            });
        receipt
    };
    let only = |code: &str, platform: &str, started: u64, verdict: Verdict| -> Receipt {
        Receipt { selection: "only".into(), only: Some(vec!["t::a".into()]), ..r(code, platform, started, verdict) }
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
            "a pass on linux and a failure on macos: failure governs",
            vec![r("c0de", "linux", 200, Verdict::Proven), r("c0de", "macos", 100, Verdict::Failed)],
            key("c0de"),
            Some("unit-macos-100"),
        ),
        ("not available never shows", vec![r("c0de", "linux", 100, Verdict::NotAvailable)], key("c0de"), None),
        ("another key gives none", vec![r("c0de", "linux", 100, Verdict::Proven)], key("beef"), None),
        ("no receipts", Vec::new(), key("c0de"), None),
        (
            "a proven reach receipt alone never governs",
            vec![reach("c0de", "linux", 100, Verdict::Proven)],
            key("c0de"),
            None,
        ),
        (
            "a proven reach receipt newer than a failed whole one: the whole one governs",
            vec![r("c0de", "linux", 100, Verdict::Failed), reach("c0de", "linux", 200, Verdict::Proven)],
            key("c0de"),
            Some("unit-linux-100"),
        ),
        ("a proven only receipt alone never governs", vec![only("c0de", "linux", 100, Verdict::Proven)], key("c0de"), None),
        (
            "a proven only receipt newer than a failed whole one: the whole one governs",
            vec![r("c0de", "linux", 100, Verdict::Failed), only("c0de", "linux", 200, Verdict::Proven)],
            key("c0de"),
            Some("unit-linux-100"),
        ),
    ];
    for (case, receipts, key, expected) in rows {
        let governing = governing_receipt(&receipts, &key, &crate::lookup::CheckRules::default(), &Narrowing::default());
        assert_eq!(governing.as_ref().map(|receipt| receipt.id.as_str()), expected, "{case}");
        if case == "a pass on linux and a failure on macos: failure governs" {
            assert_eq!(governing.as_ref().map(|receipt| receipt.platform.as_str()), Some("macos"), "{case}");
        }
    }
    let pass_beside_failure = vec![r("c0de", "linux", 200, Verdict::Proven), r("c0de", "macos", 100, Verdict::Failed)];
    let ruled: Vec<RuledRow> = vec![
        ("both platforms named", pass_beside_failure.clone(), vec!["linux", "macos"], false,
            Some(("unit-macos-100", "macos"))),
        ("failure on an uncounted platform", pass_beside_failure, vec!["linux"], false,
            Some(("unit-linux-200", "linux"))),
        ("fallback ignores uncounted and unavailable receipts", vec![r("c0de", "linux", 100, Verdict::Broken),
            r("c0de", "linux", 300, Verdict::NotAvailable), r("c0de", "macos", 200, Verdict::Hung)], vec!["linux"],
            false, Some(("unit-linux-100", "linux"))),
        ("both platforms named, only linux passes", vec![r("c0de", "linux", 100, Verdict::Proven)],
            vec!["linux", "macos"], false, None),
        ("a fresh check's pass", vec![r("c0de", "linux", 100, Verdict::Proven)], vec![], true, None),
        ("linux dispute beside a mac failure", vec![r("c0de", "linux", 100, Verdict::Proven),
            r("c0de", "linux", 200, Verdict::Failed), r("c0de", "macos", 300, Verdict::Failed)],
            vec!["linux", "macos"], false, Some(("unit-macos-300", "macos"))),
    ];
    for (case, receipts, platforms, fresh, expected) in ruled {
        let rules = crate::lookup::CheckRules {
            platforms: platforms.into_iter().map(String::from).collect(),
            fresh,
            ..Default::default()
        };
        let governing = governing_receipt(&receipts, &key("c0de"), &rules, &Narrowing::default());
        assert_eq!(governing.as_ref().map(|receipt| (receipt.id.as_str(), receipt.platform.as_str())), expected, "{case}");
    }
    let lone_flaky = vec![r("c0de", "linux", 100, Verdict::Flaky)];
    let flaky_ok_check = crate::lookup::CheckRules { flaky_ok: true, ..Default::default() };
    let flaky_ok_call = Narrowing { flaky_ok: true, ..Default::default() };
    // (case, the check's rules, the caller's narrowing, the id expected to govern)
    let flaky: Vec<(&str, crate::lookup::CheckRules, Narrowing, Option<&str>)> = vec![
        ("a lone flaky, flaky_ok set nowhere", Default::default(), Narrowing::default(), None),
        ("a lone flaky, the check's flaky_ok", flaky_ok_check, Narrowing::default(), Some("unit-linux-100")),
        ("a lone flaky, the call's flaky_ok", Default::default(), flaky_ok_call, Some("unit-linux-100")),
    ];
    for (case, rules, narrowing, expected) in flaky {
        let governing = governing_receipt(&lone_flaky, &key("c0de"), &rules, &narrowing);
        assert_eq!(governing.as_ref().map(|receipt| receipt.id.as_str()), expected, "{case}");
    }
}
