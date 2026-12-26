use crate::passed::passed;
use cjin_store::{MissingHistory, Observation, Observed, RecordTime, StoredObservation, StoredOutcome};

#[test]
fn passed_counts_only_results_that_all_passed() {
    let mut failures = Vec::new();
    for (label, outcomes, unread, expected) in [
        ("all pass", Some(vec!["pass", "pass"]), None, true),
        ("dispute", Some(vec!["pass", "fail"]), None, false),
        ("failure", Some(vec!["fail"]), None, false),
        ("error", Some(vec!["error"]), None, false),
        ("newer skip drops the pass", Some(vec!["pass", "skipped"]), None, false),
        ("only a skip", Some(vec!["skipped"]), None, false),
        ("no observations", None, None, false),
        ("pass newer than an unread record", Some(vec!["pass"]), Some(RecordTime::At(0)), true),
        ("pass older than an unread record", Some(vec!["pass"]), Some(RecordTime::At(2)), false),
        ("pass tied with an unread record", Some(vec!["pass"]), Some(RecordTime::At(1)), false),
        ("unread record without a readable time", Some(vec!["pass"]), Some(RecordTime::Unreadable), false),
        ("only an unread record", Some(vec![]), Some(RecordTime::At(0)), false),
    ] {
        let seen = outcomes.map(|outcomes| {
            let readable = (1..).zip(outcomes).map(|(i, outcome)| Observation {
                time: RecordTime::At(i), id: i.to_string(), outcome: outcome.into(), cjin: None,
            }).collect();
            match unread {
                Some(_) => Observed::Missing(MissingHistory { unread: vec![("bad".into(), "damaged".into())], readable }),
                None => Observed::Read(readable),
            }
        });
        let actual = passed(seen.as_ref(), |_| Ok(Some(String::new())), |id| Ok(unread.map(|time| StoredObservation {
            id: id.into(), test: "t".into(), key: "k".into(), time, outcome: StoredOutcome::Damaged("damaged".into()),
        })));
        if actual != Ok(expected) {
            failures.push((label, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
