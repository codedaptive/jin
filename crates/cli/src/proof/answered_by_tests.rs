use super::answered_by::answered_by;
use receipts::{Answer, Receipt, Standing, Verdict};

fn answer(id: &str, platform: &str, verdict: Verdict, started_ms: u64) -> Answer {
    let mut receipt = Receipt { id: id.into(), platform: platform.into(), ..Receipt::default() };
    receipt.outcome.verdict = verdict;
    receipt.time.started_ms = started_ms;
    Answer { receipt, in_directory: true }
}

/// This machine's proven receipt stands, 9 s old, not counted (as beside a dispute on this platform).
fn own_standing() -> Standing {
    let own = answer("own", "here", Verdict::Proven, 1_000);
    Standing {
        answer: None,
        receipt: Some(own),
        age_ms: Some(9_000),
        counts: false,
        missing_platforms: Vec::new(),
        others: Vec::new(),
        dispute: None,
    }
}

/// A row: case, the whole check's receipt, then the answer, receipt, age and counts expected.
type Row<'a> = (&'a str, Option<Answer>, Option<&'a str>, Option<&'a str>, Option<u64>, bool);

#[test]
fn answered_by_shows_the_whole_checks_receipt_with_its_own_age() {
    let now_ms = 10_000;
    let other = answer("other", "there", Verdict::Failed, 4_000);
    let rows: [Row; 3] = [
        ("another platform's receipt is shown, 6 s old, counted", Some(other), Some("other"), Some("other"), Some(6_000), true),
        ("this machine's receipt answers as it stands", Some(own_standing().receipt.unwrap()), Some("own"), Some("own"), Some(9_000), false),
        ("no receipt answers", None, None, Some("own"), Some(9_000), false),
    ];
    for (case, whole, answer_id, receipt_id, age_ms, counts) in rows {
        let got = answered_by(own_standing(), whole, now_ms);
        assert_eq!(got.answer.as_ref().map(|a| a.receipt.id.as_str()), answer_id, "{case}");
        assert_eq!(got.receipt.as_ref().map(|a| a.receipt.id.as_str()), receipt_id, "{case}");
        assert_eq!((got.age_ms, got.counts), (age_ms, counts), "{case}");
    }
}
