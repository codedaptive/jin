use crate::receipt::Verdict;
use crate::receipt::Verdict::{Broken, Failed, Flaky, Proven};

use super::{fixture_receipt, whole_check_receipt, Answer, CheckRules, Dispute, Narrowing, Standing};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

/// A receipt `id` on `platform`, started at `started_ms`, as an answer from the directory.
fn answer(id: &str, platform: &str, started_ms: u64, verdict: Verdict) -> Answer {
    Answer { receipt: fixture_receipt(id, platform, started_ms, verdict), in_directory: true }
}

/// A standing on this machine's `receipt`, whether it counts, the platforms owed and the other platforms' newest.
fn standing(receipt: Option<Answer>, counts: bool, missing: &[&str], others: Vec<Answer>) -> Standing {
    Standing {
        answer: None,
        receipt,
        age_ms: None,
        counts,
        missing_platforms: missing.iter().map(|p| (*p).into()).collect(),
        others,
        dispute: None,
    }
}

/// A standing whose own `flaky` receipt does not count but answers: not counting for want of `flaky_ok`.
fn kept_flaky(flaky: Answer, missing: &[&str], others: Vec<Answer>) -> Standing {
    Standing { answer: Some(flaky.clone()), ..standing(Some(flaky), false, missing, others) }
}

#[test]
fn whole_check_receipt_takes_any_failure_then_this_platform() {
    let mac_proven = answer("m1", MAC, 10, Proven);
    let mac_failed = answer("m2", MAC, 10, Failed);
    let linux_failed = answer("l1", LINUX, 5, Failed);
    let mut linux_disputes = standing(Some(mac_proven.clone()), true, &[], vec![linux_failed.clone()]);
    linux_disputes.dispute = Some(Dispute {
        receipts: vec![fixture_receipt("l0", LINUX, 3, Proven), linux_failed.receipt.clone()],
    });
    let plain = CheckRules::default();
    let fresh = CheckRules { fresh: true, ..Default::default() };
    let any = Narrowing::default();
    let flaky_ok = CheckRules { flaky_ok: true, ..Default::default() };
    let asked_flaky_ok = Narrowing { flaky_ok: true, ..Default::default() };
    let mac_flaky = answer("m3", MAC, 10, Flaky);
    // Asked at 1000 with a 100 ms max age: l1, started at 5, is 995 ms old.
    let max_age = Narrowing { now_ms: 1000, max_age_ms: Some(100), ..Default::default() };
    // Each row: name, standing, the check's rules, the narrowing, expected receipt id.
    let rows = [
        ("proven here, no others", standing(Some(mac_proven.clone()), true, &[], vec![]), &plain, &any, Some("m1")),
        ("proven here, another platform failed",
            standing(Some(mac_proven.clone()), true, &[], vec![linux_failed.clone()]), &plain, &any, Some("l1")),
        ("proven here, another platform proven",
            standing(Some(mac_proven.clone()), true, &[], vec![answer("l1", LINUX, 20, Proven)]), &plain, &any,
            Some("m1")),
        ("proven here, another platform owed", standing(Some(mac_proven.clone()), true, &[LINUX], vec![]), &plain,
            &any, None),
        ("failed here, a newer failure elsewhere",
            standing(Some(mac_failed.clone()), true, &[], vec![answer("l1", LINUX, 20, Failed)]), &plain, &any,
            Some("l1")),
        ("failed here, an older failure elsewhere",
            standing(Some(mac_failed.clone()), true, &[], vec![linux_failed.clone()]), &plain, &any, Some("m2")),
        ("here does not count, another platform failed",
            standing(Some(mac_failed), false, &[], vec![linux_failed.clone()]), &plain, &any, Some("l1")),
        ("another platform failed but its platform disputes", linux_disputes, &plain, &any, Some("m1")),
        ("fresh, another platform failed longer ago than the max age",
            standing(Some(mac_proven.clone()), true, &[], vec![linux_failed.clone()]), &fresh, &max_age, Some("m1")),
        ("fresh, no max age, another platform failed",
            standing(Some(mac_proven.clone()), true, &[], vec![linux_failed.clone()]), &fresh, &any,
            Some("m1")),
        ("nothing", standing(None, false, &[], vec![]), &plain, &any, None),
        ("flaky here, another platform failed", kept_flaky(mac_flaky.clone(), &[], vec![linux_failed]),
            &plain, &any, Some("l1")),
        ("proven here, another platform flaky, flaky does not count",
            standing(Some(mac_proven.clone()), true, &[], vec![answer("l2", LINUX, 5, Flaky)]), &plain, &any,
            Some("l2")),
        ("flaky here, not counting, a platform owed: flaky before owed", kept_flaky(mac_flaky.clone(), &[LINUX], vec![]),
            &plain, &any, Some("m3")),
        ("broken here, another platform flaky, flaky does not count",
            standing(Some(answer("m4", MAC, 10, Broken)), true, &[], vec![answer("l2", LINUX, 5, Flaky)]), &plain,
            &any, Some("l2")),
        ("flaky counts by the check: flaky here, none owed", standing(Some(mac_flaky.clone()), true, &[], vec![]),
            &flaky_ok, &any, Some("m3")),
        ("flaky counts by the call: proven here, another platform flaky",
            standing(Some(mac_proven), true, &[], vec![answer("l2", LINUX, 5, Flaky)]), &plain, &asked_flaky_ok,
            Some("m1")),
        ("flaky counts: flaky here, a platform owed", standing(Some(mac_flaky), true, &[LINUX], vec![]), &flaky_ok,
            &any, None),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter_map(|(name, standing, rules, narrowing, expected)| {
            let got = whole_check_receipt(&standing, rules, narrowing).map(|stood| stood.receipt.id.clone());
            (got.as_deref() != expected).then_some((name, got, expected))
        })
        .collect();
    assert!(wrong.is_empty(), "wrong rows: {wrong:?}");
}
