use serde_json::json;

use crate::receipt::{Reach, RunScope, StoredReceipt};
use crate::receipt::Verdict::{Broken, Failed, NotAvailable, Proven};

use super::{fixture_key, fixture_receipt, fixture_stored as at, newest_counting, CheckRules};

type Row = (&'static str, Vec<StoredReceipt>, Vec<&'static str>, bool, Option<(&'static str, bool)>);

#[test]
fn newest_counting_picks_the_newest_receipt_that_counts() {
    let mut other_key = at("a2", "linux", 20, Proven);
    other_key.receipt.code.before = "other".into();
    let failed_scope = StoredReceipt {
        receipt: fixture_receipt("a2", "linux", 20, Proven),
        scope: RunScope::Failed,
        in_directory: true,
    };
    let mut store_only = at("a2", "linux", 20, Proven);
    store_only.in_directory = false;
    let mut reach = at("a1", "linux", 10, Proven);
    reach.scope = RunScope::Reach;
    reach.receipt.selection = "reach".into();
    reach.receipt.reach = Some(Reach {
        base: "ba5e".into(),
        tests: Vec::new(),
        base_receipt: json!({}),
        completeness: Vec::new(),
    });
    let rows: Vec<Row> = vec![
        ("no receipts", vec![], vec![], false, None),
        ("another key", vec![at("a1", "linux", 10, Proven), other_key], vec![], false, Some(("a1", true))),
        ("not available", vec![at("a1", "linux", 10, Proven), at("a2", "linux", 20, NotAvailable)],
            vec![], false, Some(("a1", true))),
        ("failed scope", vec![at("a1", "linux", 10, Proven), failed_scope], vec![], false, Some(("a1", true))),
        ("unnamed platform", vec![at("a1", "linux", 10, Proven), at("a2", "macos", 20, Proven)],
            vec!["linux"], false, Some(("a1", true))),
        ("any platform", vec![at("a1", "linux", 10, Proven), at("a2", "macos", 20, Proven)],
            vec![], false, Some(("a2", true))),
        ("newest failed", vec![at("a1", "linux", 10, Proven), at("a2", "linux", 20, Failed)],
            vec![], true, Some(("a2", true))),
        ("newest broken", vec![at("a1", "linux", 10, Proven), at("a2", "linux", 20, Broken)],
            vec![], false, Some(("a2", true))),
        ("larger id breaks tie", vec![at("a2", "linux", 10, Proven), at("a1", "linux", 10, Proven)],
            vec![], false, Some(("a2", true))),
        ("store only", vec![at("a1", "linux", 10, Proven), store_only], vec![], false, Some(("a2", false))),
        ("a reach receipt alone", vec![reach], vec![], false, None),
    ];
    for (name, stored, platforms, fresh, expected) in rows {
        let rules = CheckRules { platforms: platforms.into_iter().map(String::from).collect(), fresh, flaky_ok: false };
        let got = newest_counting(&stored, &fixture_key(), &rules);
        assert_eq!(got.as_ref().map(|answer| (answer.receipt.id.as_str(), answer.in_directory)), expected, "{name}");
    }
}
