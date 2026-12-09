use std::collections::BTreeMap;

use crate::platform::{Here, Mismatch};
use crate::receipt::{StoredReceipt, Verdict};

use super::{fixture_key, fixture_stored, unmatched_for_key};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

type Row = (&'static str, Vec<StoredReceipt>, Option<(&'static str, Mismatch)>);

#[test]
fn unmatched_for_key_names_the_newest_receipt_and_what_differs() {
    let with_cargo = |id: &str, platform: &str, started_ms: u64, version: &str| {
        let mut stored = fixture_stored(id, platform, started_ms, Verdict::Proven);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored
    };
    let matching = with_cargo("a1", MAC, 10, "1.80");
    let other_version = with_cargo("a2", MAC, 20, "1.79");
    let linux = with_cargo("a3", LINUX, 30, "1.80");
    let mut other_key = with_cargo("a4", MAC, 40, "1.79");
    other_key.receipt.code.before = "other".into();
    let tool = Mismatch::Tool { name: "cargo".into(), recorded: "1.79".into(), current: Some("1.80".into()) };
    let platform = Mismatch::Platform { recorded: LINUX.into(), current: MAC.into() };
    // Each row: case, candidates, expected (receipt id, mismatch).
    let rows: Vec<Row> = vec![
        ("nothing", vec![], None),
        ("the newest on this platform matches", vec![other_version.clone(), with_cargo("a5", MAC, 30, "1.80")], None),
        ("the newest on this platform has another tool version", vec![matching.clone(), other_version.clone()],
            Some(("a2", tool.clone()))),
        ("only another platform's receipt", vec![linux.clone()], Some(("a3", platform))),
        ("this platform's newest beats a newer other-platform receipt", vec![linux, other_version.clone()],
            Some(("a2", tool.clone()))),
        ("another key's receipt is ignored", vec![matching, other_key], None),
    ];
    let here = Here { platform: MAC.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
    let wrong: Vec<_> = rows.into_iter().filter_map(|(case, candidates, expected)| {
        let got = unmatched_for_key(&candidates, &fixture_key(), &here)
            .map(|(answer, mismatch)| (answer.receipt.id, mismatch));
        let expected = expected.map(|(id, mismatch)| (id.to_owned(), mismatch));
        (got != expected).then_some((case, got))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
