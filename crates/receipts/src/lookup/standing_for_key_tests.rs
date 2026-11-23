use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::{StoredReceipt, Verdict};
use crate::receipt::Verdict::{Broken, Failed, Hung, Proven};

use super::{fixture_key, fixture_stored as at, standing_for_key, CheckRules, Narrowing};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";
const WINDOWS: &str = "windows-x86_64";
/// Not fresh, no max-age, asked at 100 ms.
const PLAIN: (bool, Option<u64>, u64) = (false, None, 100);

/// The standing as ids: (answer, receipt, age, counts, missing platforms).
type Seen = (Option<String>, Option<String>, Option<u64>, bool, Vec<String>);

fn seen(stored: &[StoredReceipt], platforms: &[&str], fresh: bool, narrowing: &Narrowing) -> Seen {
    let rules = CheckRules { platforms: platforms.iter().map(|p| (*p).into()).collect(), fresh };
    let got = standing_for_key(stored, &fixture_key(), &rules, narrowing);
    let id = |answer: Option<super::Answer>| answer.map(|a| a.receipt.id);
    (id(got.answer), id(got.receipt), got.age_ms, got.counts, got.missing_platforms)
}

fn ids(answer: Option<&str>, receipt: Option<&str>, age: Option<u64>, counts: bool, missing: &[&str]) -> Seen {
    let own = |id: Option<&str>| id.map(String::from);
    (own(answer), own(receipt), age, counts, missing.iter().map(|p| (*p).into()).collect())
}

#[test]
fn standing_for_key_applies_platforms_and_fresh() {
    let linux = at("a1", LINUX, 10, Proven);
    let both = &[MAC, LINUX][..];
    let any = &[][..];
    // Each row: name, receipts, named platforms, (fresh, max-age, now), expected standing.
    let rows = [
        ("no receipts", vec![], any, PLAIN, ids(None, None, None, false, &[])),
        ("no platforms: as answer_on_platform", vec![linux.clone(), at("a2", MAC, 20, Broken)], any, PLAIN,
            ids(Some("a1"), Some("a1"), Some(90), true, &[])),
        ("no platforms, none answers", vec![at("a1", LINUX, 10, Hung), at("a2", MAC, 20, Broken)], any, PLAIN,
            ids(None, Some("a2"), Some(80), true, &[])),
        ("two named, one absent", vec![linux.clone()], both, PLAIN, ids(None, None, None, false, &[MAC])),
        ("two named, both proven", vec![linux.clone(), at("a2", MAC, 20, Proven)], both, PLAIN,
            ids(Some("a2"), Some("a2"), Some(80), true, &[])),
        ("two named, one failed, the other broken", vec![at("a1", LINUX, 10, Failed), at("a2", MAC, 20, Broken)], both,
            PLAIN, ids(Some("a1"), Some("a1"), Some(90), true, &[MAC])),
        ("two named, a newer broken", vec![linux.clone(), at("a2", MAC, 20, Broken)], both, PLAIN,
            ids(None, Some("a2"), Some(80), true, &[MAC])),
        ("an unnamed platform is ignored", vec![linux.clone(), at("a2", WINDOWS, 20, Failed)], &[LINUX][..],
            PLAIN, ids(Some("a1"), Some("a1"), Some(90), true, &[])),
        ("a platform named twice is missing once", vec![], &[MAC, MAC, LINUX][..], PLAIN,
            ids(None, None, None, false, &[MAC, LINUX])),
        ("fresh without max-age", vec![linux.clone()], any, (true, None, 100),
            ids(None, Some("a1"), Some(90), false, &[])),
        ("fresh, max-age covers the age", vec![linux.clone()], any, (true, Some(90), 100),
            ids(Some("a1"), Some("a1"), Some(90), true, &[])),
        ("fresh, max-age below the age", vec![linux.clone()], any, (true, Some(89), 100),
            ids(None, Some("a1"), Some(90), false, &[])),
        ("asked before it started: age 0", vec![linux.clone()], any, (true, Some(0), 5),
            ids(Some("a1"), Some("a1"), Some(0), true, &[])),
    ];
    for (name, stored, platforms, (fresh, max_age_ms, now_ms), expected) in rows {
        let narrowing = Narrowing { here: None, max_age_ms, now_ms };
        assert_eq!(seen(&stored, platforms, fresh, &narrowing), expected, "{name}");
    }
}

#[test]
fn standing_for_key_under_here_counts_only_receipts_made_here() {
    let with_cargo = |id: &str, platform: &str, started_ms: u64, version: &str| {
        let mut stored = at(id, platform, started_ms, Verdict::Proven);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored
    };
    let other_platform = with_cargo("a1", LINUX, 30, "1.80");
    let other_version = with_cargo("a2", MAC, 20, "1.79");
    let matching = with_cargo("a3", MAC, 10, "1.80");
    let rows = [
        ("another platform is excluded", vec![other_platform.clone()], ids(None, None, None, false, &[])),
        ("another tool version is excluded", vec![other_version.clone()], ids(None, None, None, false, &[])),
        ("a matching receipt counts", vec![other_platform, other_version, matching],
            ids(Some("a3"), Some("a3"), Some(90), true, &[])),
    ];
    let here = Here { platform: MAC.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
    let narrowing = Narrowing { here: Some(here), max_age_ms: None, now_ms: 100 };
    for (name, stored, expected) in rows {
        assert_eq!(seen(&stored, &[], false, &narrowing), expected, "{name}");
    }
}

#[test]
fn standing_for_key_reports_disputes_and_counted_failures() {
    let mut store_only = at("a1", LINUX, 10, Proven);
    store_only.in_directory = false;
    // Each row: name, receipts, named platforms, expected standing, expected disputed ids.
    let rows = [
        ("disputed: shown, neither counts nor answers", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed)],
            &[][..], ids(None, Some("a2"), Some(80), false, &[]), Some(vec!["a1", "a2"])),
        ("two named, a failure on one and a pass on the other", vec![at("a1", LINUX, 10, Failed),
            at("a2", MAC, 20, Proven)], &[MAC, LINUX][..], ids(Some("a1"), Some("a1"), Some(90), true, &[]),
            None),
        ("no platforms, a failure on one and a newer pass on the other", vec![at("a1", LINUX, 10, Failed),
            at("a2", MAC, 20, Proven)], &[][..], ids(Some("a1"), Some("a1"), Some(90), true, &[]), None),
        ("a dispute on an unnamed platform is ignored", vec![at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Proven),
            at("a3", MAC, 30, Failed)], &[LINUX][..], ids(Some("a1"), Some("a1"), Some(90), true, &[]), None),
        ("a pass in the store alone is not a dispute", vec![store_only, at("a2", LINUX, 20, Failed)], &[][..],
            ids(Some("a2"), Some("a2"), Some(80), true, &[]), None),
        ("linux dispute beside a mac failure", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed),
            at("a3", MAC, 30, Failed)], &[LINUX, MAC][..],
            ids(Some("a3"), Some("a3"), Some(70), true, &[]), Some(vec!["a1", "a2"])),
        ("a newer disputed failure beside another platform's failure", vec![at("a1", LINUX, 10, Proven),
            at("a2", LINUX, 40, Failed), at("a3", MAC, 30, Failed)], &[LINUX, MAC][..],
            ids(Some("a3"), Some("a3"), Some(70), true, &[]), Some(vec!["a1", "a2"])),
    ];
    let narrowing = Narrowing { here: None, max_age_ms: None, now_ms: 100 };
    for (name, stored, platforms, expected, disputed) in rows {
        assert_eq!(seen(&stored, platforms, false, &narrowing), expected, "{name}");
        let rules = CheckRules { platforms: platforms.iter().map(|p| (*p).into()).collect(), fresh: false };
        let standing = standing_for_key(&stored, &fixture_key(), &rules, &narrowing);
        let dispute = standing.dispute;
        let got = dispute.map(|dispute| dispute.receipts.into_iter().map(|receipt| receipt.id).collect::<Vec<_>>());
        assert_eq!(got, disputed.map(|ids| ids.into_iter().map(String::from).collect()), "{name}");
    }
}
