// codechi:test zut
use super::{GroupStatus, SKIPPED, StoredResult};

#[test]
fn classifies_results_for_retention() {
    for (outcomes, output, expected) in [
        (vec!["pass"], Ok(None), (true, true, false, false)),
        (vec!["pass", "fail"], Ok(None), (true, true, true, true)),
        (vec!["fail"], Err("unreadable".into()), (true, true, true, false)),
        (vec!["error"], Ok(Some("the test was skipped when run".into())), (false, false, false, false)),
        (vec![SKIPPED], Ok(None), (false, false, false, false)),
    ] {
        let results: Vec<_> = outcomes.iter().zip(1..).map(|(&outcome, time)| StoredResult {
            id: outcome.into(), key: "a".into(), outcome: outcome.into(), forgotten: false, made: None, time: crate::RecordTime::At(time), unread: None,
        }).collect();
        let rows: Vec<_> = results.iter().map(|r| (r, false)).collect();
        let status = GroupStatus::of(&rows, &|_| Ok::<_, std::convert::Infallible>(output.clone())).unwrap();
        assert_eq!(
            (status.counts_for_retention, status.has_result, status.fails, status.disputed),
            expected, "{outcomes:?}"
        );
    }
}
