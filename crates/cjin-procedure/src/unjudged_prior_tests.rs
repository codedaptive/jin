use super::*;

#[test]
fn prior_uses_the_latest_key_or_all_keys_for_that_test() {
    let observations = HashMap::from([
        (("t".into(), "a".into()), vec![Observation { id: "1".into(), outcome: "pass".into() }]),
        (("t".into(), "b".into()), vec![Observation { id: "2".into(), outcome: "fail".into() }]),
    ]);
    for (test, latest, expected) in [
        ("t", Some("b"), Some("fail")),
        ("t", None, Some("disputed")),
        ("other", None, None),
        ("t", Some("c"), None),
    ] {
        let prior = unjudged_prior(test, latest, &observations, |_| Ok(Some(String::new()))).unwrap();
        assert_eq!(prior.as_deref(), expected, "{test} latest {latest:?}");
    }
}
