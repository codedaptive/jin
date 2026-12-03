use super::other_platform_verdict::other_platform_verdict;
use receipts::{Answer, CheckRules, Dispute, Narrowing, Receipt, Standing, Verdict};

fn receipt(id: &str, platform: &str, verdict: Verdict, started_ms: u64) -> Receipt {
    let mut receipt = Receipt { id: id.into(), platform: platform.into(), ..Receipt::default() };
    receipt.outcome.verdict = verdict;
    receipt.time.started_ms = started_ms;
    receipt
}

fn standing(others: &[&Receipt], dispute: Option<Dispute>) -> Standing {
    Standing {
        answer: None,
        receipt: None,
        age_ms: None,
        counts: false,
        missing_platforms: Vec::new(),
        others: others.iter().map(|receipt| Answer { receipt: (*receipt).clone(), in_directory: true }).collect(),
        dispute,
    }
}

/// A row: case, the standing, this machine's receipt, the narrowing, the receipt id expected.
type Row<'a> = (&'a str, Standing, Option<&'a Receipt>, &'a Narrowing, Option<&'a str>);

#[test]
fn other_platform_verdict_names_the_other_platform_receipt_the_check_stands_on() {
    let own_proven = receipt("own-proven", "here", Verdict::Proven, 200);
    let own_failed_later = receipt("own-failed", "here", Verdict::Failed, 300);
    let own_broken = receipt("own-broken", "here", Verdict::Broken, 200);
    let own_flaky_later = receipt("own-flaky", "here", Verdict::Flaky, 300);
    let other_failed = receipt("other-failed", "there", Verdict::Failed, 100);
    let other_proven = receipt("other-proven", "there", Verdict::Proven, 100);
    let other_flaky = receipt("other-flaky", "there", Verdict::Flaky, 100);
    let flaky_ok = Narrowing { flaky_ok: true, ..Narrowing::default() };
    let plain = Narrowing::default();
    let disputing = Dispute { receipts: vec![other_failed.clone(), other_proven.clone()] };
    let rows: [Row; 9] = [
        ("a failure there beside a pass here", standing(&[&other_failed], None), Some(&own_proven), &plain, Some("other-failed")),
        ("a pass there beside a pass here", standing(&[&other_proven], None), Some(&own_proven), &plain, None),
        ("a failure there and nothing here", standing(&[&other_failed], None), None, &plain, Some("other-failed")),
        ("a later failure here beside one there", standing(&[&other_failed], None), Some(&own_failed_later), &plain, None),
        ("a failure there beside a broken run here", standing(&[&other_failed], None), Some(&own_broken), &plain, Some("other-failed")),
        ("a flaky there that does not count", standing(&[&other_flaky], None), Some(&own_proven), &plain, Some("other-flaky")),
        ("a flaky there that counts", standing(&[&other_flaky], None), Some(&own_proven), &flaky_ok, None),
        ("a later flaky here beside one there", standing(&[&other_flaky], None), Some(&own_flaky_later), &plain, None),
        ("a failure on a disputing platform", standing(&[&other_failed], Some(disputing)), Some(&own_proven), &plain, None),
    ];
    for (case, stood, own, narrowing, expected) in rows {
        let found = other_platform_verdict(&stood, own, &CheckRules::default(), narrowing);
        assert_eq!(found.as_ref().map(|answer| answer.receipt.id.as_str()), expected, "{case}");
    }
}
