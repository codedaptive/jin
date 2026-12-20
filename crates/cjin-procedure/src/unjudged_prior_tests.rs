use super::*;

#[test]
fn prior_uses_only_the_latest_usable_key() {
    let observations = HashMap::from([
        (("t".into(), "a".into()), vec![Observation { id: "1".into(), outcome: "pass".into(), cjin: None }]),
        (("t".into(), "b".into()), vec![Observation { id: "2".into(), outcome: "fail".into(), cjin: None }]),
    ]);
    for (latest, unusable, expected) in [
        (None, true, Some("not known")),
        (Some("b"), false, Some("fail")),
        (None, false, None),
        (Some("c"), false, None),
    ] {
        let prior = unjudged_prior("t", latest, unusable, &observations, |_| Ok(Some(String::new()))).unwrap();
        assert_eq!(prior.as_deref(), expected, "latest {latest:?}, unusable {unusable}");
    }
}
