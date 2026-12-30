use crate::passed::passed;
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded};

#[test]
fn passed_counts_only_results_that_all_passed() {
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
            let mut records: Vec<_> = (1..).zip(outcomes).map(|(i, outcome)| Recorded::Read(Observation {
                time: RecordTime::At(i), id: i.to_string(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None,
            })).collect();
            if let Some(time) = unread {
                records.push(Recorded::Damaged(DamagedRecord { id: "bad".into(), time, reason: "damaged".into() }));
                records.sort_by_key(|row| match row {
                    Recorded::Read(row) => (row.time, false),
                    Recorded::Damaged(row) => (row.time, true),
                });
            }
            records
        });
        let actual = passed("py:a/test_x.py", seen.as_deref(), |_| Ok(Some(String::new())));
        assert_eq!(actual, Ok(expected), "{label}");
        println!("{label}: passed");
    }
}
