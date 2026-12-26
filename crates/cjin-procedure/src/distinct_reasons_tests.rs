// codechi:test zut
use super::distinct_reasons;

#[test]
fn newest_occurrence_of_each_reason_first() {
    for (groups, expected) in [
        (vec![], vec![]),
        (vec![vec!["new"], vec!["old"]], vec!["new", "old"]),
        (vec![vec!["x"], vec!["bad"], vec!["bad"]], vec!["x", "bad"]),
        (vec![vec!["bad"], vec!["lost"], vec!["bad"]], vec!["bad", "lost"]),
        (vec![vec!["m", "z"], vec!["a", "m"]], vec!["m", "z", "a"]),
    ] {
        let groups: Vec<Vec<String>> = groups.into_iter()
            .map(|reasons: Vec<&str>| reasons.into_iter().map(String::from).collect()).collect();
        assert_eq!(distinct_reasons(&groups), expected, "{groups:?}");
    }
}
