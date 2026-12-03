use std::collections::BTreeMap;

use serde_json::Value;

use crate::build::sign;
use crate::platform::Here;
use crate::receipt::{seal_receipt_built, StoredReceipt, Verdict};
use crate::receipt::Verdict::{Broken, Failed, Flaky, Hung, Proven};

use super::{fixture_key, fixture_reach, fixture_receipt, fixture_stored, standing_for_key, CheckRules, Narrowing};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";
const WINDOWS: &str = "windows-x86_64";
/// Not fresh, no max-age, asked at 100 ms.
const PLAIN: (bool, Option<u64>, u64) = (false, None, 100);

/// The build the receipts below are signed by, so the default narrowing admits them; not a build a narrowing names.
const BUILD: &str = "fixture-build";

/// `stored` made by `BUILD` and signed by it over its given id.
fn signed(mut stored: StoredReceipt) -> StoredReceipt {
    stored.receipt.build = Some(BUILD.into());
    stored.receipt.signature = Some(sign(&stored.receipt.id, BUILD));
    stored
}

/// A whole run's receipt (`fixture_stored`), signed.
fn at(id: &str, platform: &str, started_ms: u64, verdict: Verdict) -> StoredReceipt {
    signed(fixture_stored(id, platform, started_ms, verdict))
}

/// A base receipt with `verdict`, sealed and signed, as the JSON a reach receipt carries.
fn signed_base(verdict: Verdict) -> Value {
    serde_json::from_str(&seal_receipt_built(fixture_receipt("base", LINUX, 5, verdict), BUILD).text).unwrap()
}

/// The standing as ids: (answer, receipt, age, counts, missing platforms).
type Seen = (Option<String>, Option<String>, Option<u64>, bool, Vec<String>);

fn seen(stored: &[StoredReceipt], platforms: &[&str], fresh: bool, narrowing: &Narrowing) -> Seen {
    let rules = CheckRules { platforms: platforms.iter().map(|p| (*p).into()).collect(), fresh, flaky_ok: false };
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
        let narrowing = Narrowing { max_age_ms, now_ms, ..Default::default() };
        assert_eq!(seen(&stored, platforms, fresh, &narrowing), expected, "{name}");
    }
}

#[test]
fn standing_for_key_under_here_lets_the_newest_on_this_platform_govern() {
    let with_cargo = |id: &str, platform: &str, started_ms: u64, version: &str| {
        let mut stored = at(id, platform, started_ms, Verdict::Proven);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored
    };
    let other_platform = with_cargo("a1", LINUX, 30, "1.80");
    let other_version = with_cargo("a2", MAC, 20, "1.79");
    let matching = with_cargo("a3", MAC, 10, "1.80");
    let newer_matching = with_cargo("a4", MAC, 40, "1.80");
    let elsewhere = with_cargo("a5", LINUX, 30, "1.79");
    let here = Here { platform: MAC.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
    let narrowing = Narrowing { here: Some(here), now_ms: 100, ..Default::default() };
    let anywhere = Narrowing { now_ms: 100, ..Default::default() };
    // Each row: name, receipts, narrowing, expected standing.
    let rows = [
        ("another platform is excluded", vec![other_platform.clone()], narrowing.clone(),
            ids(None, None, None, false, &[])),
        ("another tool version is excluded", vec![other_version.clone()], narrowing.clone(),
            ids(None, None, None, false, &[])),
        ("a newer receipt with another tool version hides an older matching one",
            vec![other_platform, other_version.clone(), matching.clone()], narrowing.clone(),
            ids(None, None, None, false, &[])),
        ("a matching receipt newer than a non-matching one counts", vec![matching, other_version, newer_matching],
            narrowing, ids(Some("a4"), Some("a4"), Some(60), true, &[])),
        ("here None counts another platform with other tools", vec![elsewhere], anywhere,
            ids(Some("a5"), Some("a5"), Some(70), true, &[])),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(name, stored, narrowing, expected)| {
        let got = seen(&stored, &[], false, &narrowing);
        (got != expected).then_some((name, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}

#[test]
fn standing_for_key_under_here_judges_other_named_platforms_as_recorded() {
    let with_cargo = |id: &str, platform: &str, started_ms: u64, verdict: Verdict, version: &str| {
        let mut stored = at(id, platform, started_ms, verdict);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored
    };
    let mac_match = with_cargo("m1", MAC, 10, Proven, "1.80");
    let mac_mismatch = with_cargo("m2", MAC, 30, Proven, "1.79");
    let linux_pass = with_cargo("l1", LINUX, 20, Proven, "1.79");
    let here = Here { platform: MAC.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
    let narrowing = Narrowing { here: Some(here), now_ms: 100, ..Default::default() };
    // Each row: name, receipts, expected standing.
    let rows = [
        ("this platform matching alone owes the other", vec![mac_match.clone()],
            ids(Some("m1"), Some("m1"), Some(90), true, &[LINUX])),
        ("a newer tool mismatch here hides the older match and owes this platform",
            vec![mac_match, mac_mismatch, linux_pass], ids(None, None, None, false, &[MAC])),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(name, stored, expected)| {
        let got = seen(&stored, &[MAC, LINUX], false, &narrowing);
        (got != expected).then_some((name, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}

#[test]
fn standing_for_key_under_here_answers_for_this_platform_with_the_others_beside() {
    let with_cargo = |id: &str, platform: &str, started_ms: u64, verdict: Verdict, version: &str| {
        let mut stored = at(id, platform, started_ms, verdict);
        stored.receipt.tools = BTreeMap::from([("cargo".into(), version.into())]);
        stored
    };
    let mac = with_cargo("m1", MAC, 10, Proven, "1.80");
    // Another platform's tools are not matched against this machine's.
    let linux_pass = with_cargo("l1", LINUX, 20, Proven, "1.79");
    let linux_failure = with_cargo("l2", LINUX, 30, Failed, "1.79");
    let here = Here { platform: MAC.into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
    let narrowing = Narrowing { here: Some(here), now_ms: 100, ..Default::default() };
    let both = &[MAC, LINUX][..];
    // Each row: name, receipts, named platforms, expected standing, expected other platforms' ids.
    let rows = [
        ("this platform proven, the other newer proven", vec![mac.clone(), linux_pass.clone()], both,
            ids(Some("m1"), Some("m1"), Some(90), true, &[]), vec!["l1"]),
        ("this platform proven, the other failed", vec![mac.clone(), linux_failure.clone()], both,
            ids(Some("m1"), Some("m1"), Some(90), true, &[]), vec!["l2"]),
        ("this platform absent, the other proven", vec![linux_pass.clone()], both,
            ids(None, None, None, false, &[MAC]), vec!["l1"]),
        ("a dispute on the other platform only", vec![mac.clone(), linux_pass.clone(), linux_failure], both,
            ids(Some("m1"), Some("m1"), Some(90), true, &[]), vec!["l2"]),
        ("no platforms named", vec![mac, linux_pass], &[][..], ids(Some("m1"), Some("m1"), Some(90), true, &[]),
            vec![]),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(name, stored, platforms, expected, others)| {
        let rules = CheckRules {
            platforms: platforms.iter().map(|p| (*p).into()).collect(),
            fresh: false,
            flaky_ok: false,
        };
        let got_others: Vec<String> = standing_for_key(&stored, &fixture_key(), &rules, &narrowing)
            .others
            .into_iter()
            .map(|other| other.receipt.id)
            .collect();
        let got = (seen(&stored, platforms, false, &narrowing), got_others);
        let expected = (expected, others.into_iter().map(String::from).collect::<Vec<_>>());
        (got != expected).then_some((name, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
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
    let narrowing = Narrowing { now_ms: 100, ..Default::default() };
    for (name, stored, platforms, expected, disputed) in rows {
        assert_eq!(seen(&stored, platforms, false, &narrowing), expected, "{name}");
        let rules = CheckRules {
            platforms: platforms.iter().map(|p| (*p).into()).collect(),
            fresh: false,
            flaky_ok: false,
        };
        let standing = standing_for_key(&stored, &fixture_key(), &rules, &narrowing);
        let dispute = standing.dispute;
        let got = dispute.map(|dispute| dispute.receipts.into_iter().map(|receipt| receipt.id).collect::<Vec<_>>());
        assert_eq!(got, disputed.map(|ids| ids.into_iter().map(String::from).collect()), "{name}");
    }
}

#[test]
fn standing_for_key_stands_a_flaky_receipt_and_counts_it_only_where_flaky_counts() {
    let lone = vec![at("f1", LINUX, 10, Flaky)];
    let both = &[LINUX, MAC][..];
    let any = &[][..];
    // Each row: name, receipts, named platforms, the check's flaky_ok, --flaky-ok, expected standing.
    let rows = [
        ("a lone flaky, nothing set: answers, does not count", lone.clone(), any, false, false,
            ids(Some("f1"), Some("f1"), Some(90), false, &[])),
        ("a lone flaky, the check's flaky_ok", lone.clone(), any, true, false,
            ids(Some("f1"), Some("f1"), Some(90), true, &[])),
        ("a lone flaky, --flaky-ok", lone.clone(), any, false, true, ids(Some("f1"), Some("f1"), Some(90), true, &[])),
        ("no platforms named, a newer proven beside an older flaky", vec![at("p1", MAC, 20, Proven),
            at("f1", LINUX, 10, Flaky)], any, false, false, ids(Some("f1"), Some("f1"), Some(90), false, &[])),
        ("a failed beside a flaky", vec![at("x1", MAC, 10, Failed), at("f1", LINUX, 20, Flaky)], any, false, false,
            ids(Some("x1"), Some("x1"), Some(90), true, &[])),
        ("two named, one flaky, the other absent", lone.clone(), both, false, false,
            ids(Some("f1"), Some("f1"), Some(90), false, &[MAC])),
        ("two named, one flaky that counts, the other absent", lone, both, true, false,
            ids(None, None, None, false, &[MAC])),
        ("two named, a newer proven and an older flaky that counts", vec![at("p1", LINUX, 20, Proven),
            at("f1", MAC, 10, Flaky)], both, true, false, ids(Some("f1"), Some("f1"), Some(90), true, &[])),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(name, stored, platforms, flaky_ok, asked, expected)| {
        let rules = CheckRules { platforms: platforms.iter().map(|p| (*p).into()).collect(), fresh: false, flaky_ok };
        let narrowing = Narrowing { now_ms: 100, flaky_ok: asked, ..Default::default() };
        let got = standing_for_key(&stored, &fixture_key(), &rules, &narrowing);
        let id = |answer: Option<super::Answer>| answer.map(|a| a.receipt.id);
        let got = (id(got.answer), id(got.receipt), got.age_ms, got.counts, got.missing_platforms);
        (got != expected).then_some((name, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}

#[test]
fn standing_for_key_counts_a_sound_reach_receipt_only_under_reach_ok() {
    let sound = signed(fixture_reach("r1", LINUX, 10, Proven, signed_base(Proven)));
    let unsound = signed(fixture_reach("r1", LINUX, 10, Proven, signed_base(Failed)));
    // Replaced in the directory by the newer whole run, so it is held in the store only.
    let mut replaced = sound.clone();
    replaced.in_directory = false;
    // Each row: name, receipts, reach_ok, expected standing.
    let rows = [
        ("a sound reach receipt without reach_ok", vec![sound.clone()], false, ids(None, None, None, false, &[])),
        ("a sound reach receipt with reach_ok", vec![sound], true, ids(Some("r1"), Some("r1"), Some(90), true, &[])),
        ("an unsound reach receipt (base failed) with reach_ok", vec![unsound], true,
            ids(None, None, None, false, &[])),
        ("a newer failed whole run beside a sound older reach receipt", vec![replaced, at("f2", LINUX, 20, Failed)],
            true, ids(Some("f2"), Some("f2"), Some(80), true, &[])),
    ];
    let wrong: Vec<(&str, Seen)> = rows
        .into_iter()
        .map(|(name, stored, reach_ok, expected)| {
            let narrowing = Narrowing { now_ms: 100, reach_ok, ..Default::default() };
            (name, seen(&stored, &[], false, &narrowing), expected)
        })
        .filter(|(_, got, expected)| got != expected)
        .map(|(name, got, _)| (name, got))
        .collect();
    assert!(wrong.is_empty(), "rows with the wrong standing: {wrong:?}");
}

#[test]
fn standing_for_key_newest_attempt_under_build_narrowing() {
    let signed = |id, started, verdict, build| {
        let mut stored = at(id, LINUX, started, verdict);
        stored.receipt = seal_receipt_built(stored.receipt, build).receipt;
        stored
    };
    let mut older = signed("older", 10, Proven, "build-one");
    older.in_directory = false;
    let refused = signed("later", 20, Failed, "build-two");
    let admitted = signed("later", 20, Failed, "build-one");
    let refused_id = refused.receipt.id.clone();
    let admitted_id = admitted.receipt.id.clone();
    let build = Narrowing { now_ms: 100, build: Some("build-one".into()), ..Default::default() };
    let rows = [
        ("later other build shadows pass", vec![older.clone(), refused.clone()], build.clone(),
            ids(None, None, None, false, &[])),
        ("later same build failure stands", vec![older.clone(), admitted], build,
            ids(Some(&admitted_id), Some(&admitted_id), Some(80), true, &[])),
        ("default narrowing: later unsigned shadows signed pass",
            vec![older.clone(), fixture_stored("unsigned", LINUX, 20, Proven)],
            Narrowing { now_ms: 100, ..Default::default() }, ids(None, None, None, false, &[])),
        ("default narrowing: later failure stands", vec![older, refused],
            Narrowing { now_ms: 100, ..Default::default() },
            ids(Some(&refused_id), Some(&refused_id), Some(80), true, &[])),
    ];
    let wrong: Vec<_> = rows.into_iter().filter_map(|(name, stored, narrowing, expected)| {
        let got = seen(&stored, &[], false, &narrowing);
        (got != expected).then_some((name, got, expected))
    }).collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}

#[test]
fn standing_for_key_never_stands_on_an_only_receipt() {
    // A signed proven receipt of an `--only` run stored as `Whole`, as a hand-placed scope file would say.
    let only = |id: &str, started_ms: u64| {
        let mut stored = at(id, LINUX, started_ms, Proven);
        stored.receipt.selection = "only".into();
        stored.receipt.only = Some(vec!["t::a".into()]);
        stored
    };
    // Each row: name, receipts, reach_ok, expected standing.
    let rows = [
        ("an only receipt alone", vec![only("o1", 10)], false, ids(None, None, None, false, &[])),
        ("an only receipt alone, reach_ok", vec![only("o1", 10)], true, ids(None, None, None, false, &[])),
        ("a newer only receipt beside a whole pass", vec![at("a1", LINUX, 10, Proven), only("o2", 20)], false,
            ids(Some("a1"), Some("a1"), Some(90), true, &[])),
    ];
    let wrong: Vec<(&str, Seen)> = rows
        .into_iter()
        .map(|(name, stored, reach_ok, expected)| {
            let narrowing = Narrowing { now_ms: 100, reach_ok, ..Default::default() };
            (name, seen(&stored, &[], false, &narrowing), expected)
        })
        .filter(|(_, got, expected)| got != expected)
        .map(|(name, got, _)| (name, got))
        .collect();
    assert!(wrong.is_empty(), "rows with the wrong standing: {wrong:?}");
}
