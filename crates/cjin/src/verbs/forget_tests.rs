// codechi:test zut
use super::*;

#[test]
fn judged_uses_the_stored_outcome_not_skip_text() {
    for (outcome, kept, held) in [
        ("error", vec![("e1", "error")], vec!["k"]),
        ("skipped", vec![], vec![]),
    ] {
        let observations = HashMap::from([(("t".into(), "k".into()), vec![Observation {
            id: "e1".into(), outcome: outcome.into(), cjin: None,
        }])]);
        let result = judged("t", &observations, HashSet::from(["k".into()]), |id| {
            assert_eq!(id, "e1");
            Ok(Some("the test was skipped when run".into()))
        }).unwrap();
        assert_eq!(result.kept.iter().map(|o| (o.id.as_str(), o.outcome.as_str())).collect::<Vec<_>>(), kept, "{outcome}");
        assert_eq!(result.held, held, "{outcome}");
        assert!(result.missing.is_empty(), "{outcome}");
    }
}
