use crate::receipt::{StoredReceipt, Verdict};
use crate::receipt::Verdict::{Broken, Failed, Flaky, Proven};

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

fn with_mismatched_signature(id: &str, started_ms: u64, verdict: Verdict) -> StoredReceipt {
    let mut stored = at(id, LINUX, started_ms, verdict);
    stored.receipt.signature = Some(crate::build::sign(id, "another-build"));
    stored
}

#[test]
fn agreeing_older_returns_the_older_receipts_a_newer_valid_one_makes_removable() {
    let mut store_only = fixture_stored("a1", LINUX, 10, Proven);
    store_only.in_directory = false;
    let mut other_key = fixture_stored("a1", LINUX, 10, Proven);
    other_key.receipt.check.definition_hash = "cd34".into();
    // Each row: name, asking platform, receipts, expected ids returned.
    let rows: [(&str, &str, Vec<StoredReceipt>, &[&str]); 22] = [
        ("one receipt", LINUX, vec![at("a1", LINUX, 10, Proven)], &[]),
        ("an older valid agreeing pass stays", LINUX, vec![at("a2", LINUX, 20, Proven), at("a1", LINUX, 10, Proven)], &[]),
        ("older agreeing failures stay", LINUX, vec![at("a3", LINUX, 30, Failed), at("a1", LINUX, 10, Failed),
            at("a2", LINUX, 20, Failed)], &[]),
        ("a newer broken run is not the one kept", LINUX, vec![at("a1", LINUX, 10, Proven),
            fixture_stored("a2", LINUX, 20, Proven), at("a3", LINUX, 30, Broken)], &[]),
        ("an older broken run is not returned", LINUX, vec![at("a1", LINUX, 10, Broken), at("a2", LINUX, 20, Proven)], &[]),
        ("only the asking platform is pruned", LINUX, vec![at("a4", MAC, 40, Proven), fixture_stored("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven), fixture_stored("a3", MAC, 30, Proven)], &["a1"]),
        ("asking mac prunes only its older unsigned failure", MAC, vec![at("a4", MAC, 40, Failed),
            fixture_stored("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Proven), fixture_stored("a3", MAC, 30, Failed)], &["a3"]),
        ("asking platform disputes while another agrees", LINUX, vec![fixture_stored("a0", LINUX, 5, Proven),
            at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed), at("a3", MAC, 30, Proven), at("a4", MAC, 40, Proven)], &[]),
        ("another platform disputes while asking platform agrees", MAC, vec![at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Failed), fixture_stored("a3", MAC, 30, Proven), at("a4", MAC, 40, Proven)], &["a3"]),
        ("store alone or another key", LINUX, vec![store_only, other_key, at("a2", LINUX, 20, Proven)], &[]),
        ("a newer unsigned receipt stays", LINUX, vec![fixture_stored("a0", LINUX, 5, Proven), at("a1", LINUX, 10, Proven),
            fixture_stored("a2", LINUX, 20, Proven)], &["a0"]),
        ("a newer mismatched signature stays", LINUX, vec![with_mismatched_signature("a0", 5, Proven),
            at("a1", LINUX, 10, Proven), with_mismatched_signature("a2", 20, Proven)], &["a0"]),
        ("older unsigned receipt goes with a signed newest", LINUX, vec![fixture_stored("a1", LINUX, 10, Proven),
            at("a2", LINUX, 20, Proven)], &["a1"]),
        ("unsigned failure does not dispute signed passes", LINUX, vec![at("a1", LINUX, 10, Proven),
            fixture_stored("a2", LINUX, 20, Failed), at("a3", LINUX, 30, Proven)], &["a2"]),
        ("older mismatched failure goes with a signed newer pass", LINUX, vec![with_mismatched_signature("a1", 10, Failed),
            at("a2", LINUX, 20, Proven)], &["a1"]),
        ("only invalid receipts: nothing removed", LINUX, vec![fixture_stored("a1", LINUX, 10, Proven),
            fixture_stored("a2", LINUX, 20, Proven), with_mismatched_signature("a3", 30, Proven)], &[]),
        ("a dispute among valid ones removes nothing, invalid included", LINUX, vec![fixture_stored("a0", LINUX, 5, Proven),
            at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed)], &[]),
        ("an older invalid broken run goes", LINUX, vec![fixture_stored("a1", LINUX, 10, Broken),
            at("a2", LINUX, 20, Proven)], &["a1"]),
        ("another platform's older invalid receipt stays", LINUX, vec![fixture_stored("a1", MAC, 10, Proven),
            at("a2", LINUX, 20, Proven)], &[]),
        ("an older flaky agrees with a newer proven", LINUX, vec![fixture_stored("a0", LINUX, 5, Proven),
            at("a1", LINUX, 10, Flaky), at("a2", LINUX, 20, Proven)], &["a0"]),
        ("an older proven agrees with a newer flaky", LINUX, vec![fixture_stored("a0", LINUX, 5, Proven),
            at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Flaky)], &["a0"]),
        ("a flaky beside a failure disputes", LINUX, vec![fixture_stored("a0", LINUX, 5, Proven),
            at("a1", LINUX, 10, Flaky), at("a2", LINUX, 20, Failed)], &[]),
    ];
    for (name, platform, stored, expected) in rows {
        let older = agreeing_older(&stored, &fixture_key(), platform);
        let got: Vec<&str> = older.into_iter().map(|stored| stored.receipt.id.as_str()).collect();
        assert_eq!(got, expected, "{name}");
    }
}
