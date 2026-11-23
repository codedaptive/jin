use crate::receipt::StoredReceipt;
use crate::receipt::Verdict::{Broken, Failed, Proven};

use super::{agreeing_older, fixture_key, fixture_stored as at};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn agreeing_older_returns_what_a_newer_agreeing_receipt_makes_redundant() {
    let mut store_only = at("a1", LINUX, 10, Proven);
    store_only.in_directory = false;
    let mut other_key = at("a1", LINUX, 10, Proven);
    other_key.receipt.check.definition_hash = "cd34".into();
    // Each row: name, receipts, expected ids returned.
    let rows: [(&str, Vec<StoredReceipt>, &[&str]); 10] = [
        ("one receipt", vec![at("a1", LINUX, 10, Proven)], &[]),
        ("two passes", vec![at("a2", LINUX, 20, Proven), at("a1", LINUX, 10, Proven)], &["a1"]),
        ("three failures", vec![at("a3", LINUX, 30, Failed), at("a1", LINUX, 10, Failed), at("a2", LINUX, 20, Failed)],
            &["a1", "a2"]),
        ("a dispute on one platform keeps all", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed),
            at("a3", LINUX, 30, Proven)], &[]),
        ("a newer broken run is not the one kept", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Proven),
            at("a3", LINUX, 30, Broken)], &["a1"]),
        ("an older broken run is not agreeing", vec![at("a1", LINUX, 10, Broken), at("a2", LINUX, 20, Proven)], &[]),
        ("each platform on its own", vec![at("a4", MAC, 40, Proven), at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven), at("a3", MAC, 30, Proven)], &["a1", "a3"]),
        ("different platforms prune their older agreeing receipts", vec![at("a4", MAC, 40, Failed), at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven), at("a3", MAC, 30, Failed)], &["a1", "a3"]),
        ("one platform disputes while another agrees", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed),
            at("a3", MAC, 30, Proven), at("a4", MAC, 40, Proven)], &["a3"]),
        ("store alone or another key", vec![store_only, other_key, at("a2", LINUX, 20, Proven)], &[]),
    ];
    for (name, stored, expected) in rows {
        let older = agreeing_older(&stored, &fixture_key());
        let got: Vec<&str> = older.into_iter().map(|stored| stored.receipt.id.as_str()).collect();
        assert_eq!(got, expected, "{name}");
    }
}
