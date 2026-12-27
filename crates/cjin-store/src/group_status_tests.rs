// codechi:test zut
use super::{RunnerKinds, GroupStatus, SKIPPED, StoredResult};

#[test]
fn classifies_results_for_retention() {
    let empty = RunnerKinds::new();
    let swift = RunnerKinds::from([("sw".into(), "swift".into())]);
    let sentence = "the test was skipped when run, so it proves nothing";
    for (kinds, outcomes, output, expected) in [
        (&swift, vec![("error", false, false)], Ok(Some(sentence.into())), (false, false, false, false)),
        (&empty, vec![("error", false, false)], Ok(Some(sentence.into())), (true, true, true, false)),
        (&empty, vec![("pass", false, false)], Ok(None), (true, true, false, false)),
        (&empty, vec![("pass", false, false), ("fail", false, false)], Ok(None), (true, true, true, true)),
        (&empty, vec![("fail", false, false)], Err("unreadable".into()), (true, true, true, false)),
        (&empty, vec![("error", false, false)], Ok(Some("the runner did not run exactly one test: 1 skipped".into())), (false, false, false, false)),
        (&empty, vec![(SKIPPED, false, false)], Ok(None), (false, false, false, false)),
        (&empty, vec![("error", true, false)], Ok(Some("assertion failed".into())), (false, false, false, false)),
        (&empty, vec![("pass", true, false)], Ok(None), (false, false, false, false)),
        (&empty, vec![("error", true, false), ("pass", false, false)], Ok(Some("assertion failed".into())), (true, true, false, false)),
        (&empty, vec![("error", true, true)], Ok(Some("assertion failed".into())), (false, false, false, false)),
    ] {
        let results: Vec<_> = outcomes.iter().zip(1..).map(|(&(outcome, forgotten, _), serial)| StoredResult {
            serial, id: outcome.into(), key: "a".into(), outcome: outcome.into(), forgotten,
            made: Some((("r".into(), "root".into()), 1)), time: crate::RecordTime::At(serial), unread: None,
        }).collect();
        let rows: Vec<_> = results.iter().zip(&outcomes).map(|(r, (_, _, older))| (r, *older)).collect();
        let called = std::cell::RefCell::new(Vec::new());
        let status = GroupStatus::of(kinds, "sw:a", &rows, &|serial| {
            called.borrow_mut().push(serial);
            Ok::<_, std::convert::Infallible>(output.clone())
        }).unwrap();
        assert_eq!(
            (status.counts_for_retention, status.has_result, status.fails, status.disputed),
            expected, "{outcomes:?}"
        );
        assert!(results.iter().filter(|r| r.forgotten).all(|r| !called.borrow().contains(&r.serial)), "{outcomes:?}");
    }
}
