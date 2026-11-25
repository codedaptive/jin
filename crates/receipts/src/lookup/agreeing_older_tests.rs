use crate::receipt::{StoredReceipt, Verdict};
use crate::receipt::Verdict::{Broken, Failed, Proven};

use super::{agreeing_older, fixture_key, fixture_stored};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";
const BUILD: &str = "build-one";

fn at(id: &str, platform: &str, started_ms: u64, verdict: Verdict) -> StoredReceipt {
    let mut stored = fixture_stored(id, platform, started_ms, verdict);
    stored.receipt.build = Some(BUILD.into());
    stored.receipt.signature = Some(crate::build::sign(&stored.receipt.id, BUILD));
    stored
}

#[test]
fn agreeing_older_returns_what_a_newer_agreeing_receipt_makes_redundant() {
    let mut store_only = at("a1", LINUX, 10, Proven);
    store_only.in_directory = false;
    let mut other_key = at("a1", LINUX, 10, Proven);
    other_key.receipt.check.definition_hash = "cd34".into();
    let mut mismatched = at("a2", LINUX, 20, Proven);
    mismatched.receipt.signature = Some(crate::build::sign("a2", "another-build"));
    // Each row: name, asking platform, receipts, expected ids returned.
    let rows: [(&str, &str, Vec<StoredReceipt>, &[&str]); 17] = [
        ("one receipt", LINUX, vec![at("a1", LINUX, 10, Proven)], &[]),
        ("same platform removes its older pass", LINUX, vec![at("a2", LINUX, 20, Proven), at("a1", LINUX, 10, Proven)], &["a1"]),
        ("three failures", LINUX, vec![at("a3", LINUX, 30, Failed), at("a1", LINUX, 10, Failed), at("a2", LINUX, 20, Failed)],
            &["a1", "a2"]),
        ("a dispute on the asking platform keeps all", LINUX, vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed),
            at("a3", LINUX, 30, Proven)], &[]),
        ("a newer broken run is not the one kept", LINUX, vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Proven),
            at("a3", LINUX, 30, Broken)], &["a1"]),
        ("an older broken run is not agreeing", LINUX, vec![at("a1", LINUX, 10, Broken), at("a2", LINUX, 20, Proven)], &[]),
        ("only the asking platform is pruned", LINUX, vec![at("a4", MAC, 40, Proven), at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven), at("a3", MAC, 30, Proven)], &["a1"]),
        ("asking mac prunes only its older failure", MAC, vec![at("a4", MAC, 40, Failed), at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven), at("a3", MAC, 30, Failed)], &["a3"]),
        ("asking platform disputes while another agrees", LINUX, vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed),
            at("a3", MAC, 30, Proven), at("a4", MAC, 40, Proven)], &[]),
        ("another platform disputes while asking platform agrees", MAC, vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed),
            at("a3", MAC, 30, Proven), at("a4", MAC, 40, Proven)], &["a3"]),
        ("another platform's older agreeing receipt is kept", LINUX, vec![at("a1", MAC, 10, Proven),
            at("a2", MAC, 20, Proven)], &[]),
        ("store alone or another key", LINUX, vec![store_only, other_key, at("a2", LINUX, 20, Proven)], &[]),
        ("newer unsigned receipt is absent", LINUX, vec![at("a1", LINUX, 10, Proven),
            fixture_stored("a2", LINUX, 20, Proven)], &[]),
        ("newer mismatched signature is absent", LINUX, vec![at("a1", LINUX, 10, Proven), mismatched], &[]),
        ("newer signed receipt removes older signed receipt", LINUX, vec![at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven)], &["a1"]),
        ("older unsigned receipt is untouched", LINUX, vec![fixture_stored("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven)], &[]),
        ("unsigned failure does not dispute signed passes", LINUX, vec![at("a1", LINUX, 10, Proven),
            fixture_stored("a2", LINUX, 20, Failed), at("a3", LINUX, 30, Proven)], &["a1"]),
    ];
    for (name, platform, stored, expected) in rows {
        let older = agreeing_older(&stored, &fixture_key(), platform);
        let got: Vec<&str> = older.into_iter().map(|stored| stored.receipt.id.as_str()).collect();
        assert_eq!(got, expected, "{name}");
    }
}
