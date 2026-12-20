// codechi:test zut
use super::*;

#[test]
fn judged_holds_and_clears_read_keys_only() {
    let error = |test: &str| {
        ((test.to_owned(), "k".into()), Observed::Read(vec![Observation {
            id: "r1".into(), outcome: "error".into(), cjin: None,
        }]))
    };
    let unread = |key: &str, why: &str| (("p:t".into(), key.to_owned()), Observed::Missing(why.into()));
    for (name, observations, holding, held, reasons, missing) in [
        ("held error", HashMap::from([error("p:t")]), HashSet::from(["k".into()]), vec!["k"], vec![], Vec::<String>::new()),
        ("unheld error", HashMap::from([error("p:t")]), HashSet::new(), vec![], vec![], vec![]),
        (
            "two unreadable keys",
            HashMap::from([unread("", "why a"), unread("x", "why b")]),
            HashSet::from(["".into(), "x".into()]), vec![], vec!["why a", "why b"], vec![],
        ),
        (
            "held error beside unreadable key",
            HashMap::from([error("p:t"), unread("x", "why")]),
            HashSet::from(["k".into(), "x".into()]), vec!["k"], vec!["why"], vec![],
        ),
        ("another test", HashMap::from([error("p:other")]), HashSet::from(["k".into()]), vec![], vec![], vec![]),
    ] {
        let mut result = judged("p:t", &observations, holding, |_| Ok(Some(String::new()))).unwrap();
        result.held.sort();
        result.unread.sort();
        assert_eq!(result.held, held, "{name}");
        assert_eq!(result.unread, reasons, "{name}");
        assert_eq!(result.missing, missing, "{name}");
    }
}
