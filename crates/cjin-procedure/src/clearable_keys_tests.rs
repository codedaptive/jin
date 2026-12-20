// codechi:test zut
use cjin_store::{Observation, Observed};
use std::collections::HashMap;

#[test]
fn clearable_keys_selects_errors_and_disputes_for_the_test() {
    let many: Vec<(&str, &str, Vec<&str>)> = ["k8", "k7", "k6", "k5", "k4", "k3", "k2", "k1"].into_iter()
        .map(|key| ("test", key, vec!["error"])).collect();
    let cases = [
        ("pass", vec![("test", "k1", vec!["pass"])], true, vec![]),
        ("fail", vec![("test", "k1", vec!["fail"])], true, vec![]),
        ("dispute", vec![("test", "k1", vec!["pass", "error"])], true, vec!["k1"]),
        ("mixed tests", vec![("test", "k1", vec!["error"]), ("test", "k2", vec!["pass"]),
            ("other", "k3", vec!["error"])], true, vec!["k1"]),
        ("sorted", many, true, vec!["k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8"]),
        ("unreadable output", vec![("test", "k1", vec!["error"])], false, vec![]),
    ];
    for (label, entries, readable, expected) in cases {
        let observations: HashMap<_, _> = entries.into_iter().map(|(test, key, outcomes)| {
            let values = outcomes.into_iter().enumerate().map(|(i, outcome)| Observation {
                cjin: None,
                id: format!("{test}-{key}-{i}"), outcome: outcome.into(),
            }).collect();
            ((test.to_string(), key.to_string()), Observed::Read(values))
        }).chain([(("test".into(), "damaged".into()), Observed::Missing("bad record".into()))]).collect();
        let output = |_: &str| if readable { Ok(Some("plain text".into())) } else { Err("output file gone".to_string()) };
        assert_eq!(crate::clearable_keys("test", &observations, &output).unwrap(), expected, "{label}");
        println!("{label}: passed");
    }
}
