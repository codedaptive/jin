// codechi:test zut
use cjin_store::Observation;
use std::collections::HashMap;

#[test]
fn judge_forget_plans_the_forget() {
    let many: Vec<(&str, &str, Vec<&str>)> = ["k8", "k7", "k6", "k5", "k4", "k3", "k2", "k1"]
        .into_iter().map(|key| ("test", key, vec!["error"])).collect();
    let none: fn(&str) -> bool = |_| false;
    let all: fn(&str) -> bool = |_| true;
    let oldest: fn(&str) -> bool = |id| id == "test-k1-0";
    let cases = [
        ("pass", vec![("test", "k1", vec!["pass"])], vec![], none, vec![], None, vec![]),
        ("fail", vec![("test", "k1", vec!["fail"])], vec![], none, vec![], None, vec![]),
        ("dispute without error", vec![("test", "k1", vec!["pass", "fail"])], vec![], none,
            vec!["k1"], None, vec![]),
        ("empty held key excluded", vec![("test", "k1", vec![]), ("test", "k2", vec!["error"])],
            vec!["k1", "k2"], none, vec!["k2"], Some("error"), vec![]),
        ("pass and error", vec![("test", "k1", vec!["pass", "error"])], vec![], none,
            vec!["k1"], None, vec![]),
        ("fail and error on other code", vec![("test", "k1", vec!["fail", "error"])], vec![], none,
            vec!["k1"], None, vec![]),
        ("fail and error holding", vec![("test", "k1", vec!["fail", "error"])], vec!["k1"], none,
            vec!["k1"], Some("fail"), vec![]),
        ("holding error", vec![("test", "k1", vec!["error"])], vec!["k1"], none,
            vec!["k1"], Some("error"), vec![]),
        ("holding dispute", vec![("test", "k1", vec!["pass"]), ("test", "k2", vec!["error"])],
            vec!["k1", "k2"], none, vec!["k1", "k2"], Some("disputed"), vec![]),
        ("error not holding", vec![("test", "k1", vec!["pass"]), ("test", "k2", vec!["error"])],
            vec!["k1"], none, vec!["k2"], Some("pass"), vec![]),
        ("other test ignored", vec![("other", "k1", vec!["error"])], vec!["k1"], none,
            vec![], None, vec![]),
        ("sorted clear", many.clone(), vec![], none, vec!["k1", "k2", "k3", "k4", "k5", "k6", "k7", "k8"],
            None, vec![]),
        ("sorted unreadable", many, vec![], all, vec![], None,
            vec!["test-k1-0", "test-k2-0", "test-k3-0", "test-k4-0", "test-k5-0", "test-k6-0", "test-k7-0", "test-k8-0"]),
        ("older unreadable beside readable", vec![("test", "k1", vec!["error", "pass"])], vec![], oldest,
            vec![], None, vec!["test-k1-0"]),
        ("every unreadable named once", vec![("test", "k1", vec!["error", "error"])], vec![], all,
            vec![], None, vec!["test-k1-0", "test-k1-1"]),
    ];
    let mut failures = Vec::new();
    for (label, entries, holding, gone, clear, held, unreadable) in cases {
        let result = std::panic::catch_unwind(|| {
            let observations: HashMap<_, _> = entries.into_iter().map(|(test, key, outcomes)| {
                let values = outcomes.into_iter().enumerate().map(|(i, outcome)| Observation {
                    id: format!("{test}-{key}-{i}"), outcome: outcome.into(),
                }).collect();
                ((test.to_string(), key.to_string()), values)
            }).collect();
            let holding: Vec<String> = holding.into_iter().map(str::to_string).collect();
            let output = |id: &str| if gone(id) { Err("output file gone".to_string()) } else { Ok(Some("plain text".into())) };
            let plan = crate::judge_forget("test", &observations, &holding, &output).unwrap();
            assert_eq!(plan.clear, clear, "{label}: clear");
            assert_eq!(plan.holding.as_ref().map(|answer| answer.outcome.as_str()), held, "{label}: holding");
            assert_eq!(plan.unreadable, unreadable, "{label}: unreadable");
            println!("{label}: passed");
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
