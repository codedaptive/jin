// codechi:test zut
use super::group_reasons;

#[test]
fn ids_keep_their_first_place_and_reasons_ascend() {
    for (case, pairs, expected) in [
        ("empty", vec![], vec![]),
        ("first appearance order", vec![("z", "A"), ("a", "B")], vec![vec!["A"], vec!["B"]]),
        ("an id met again", vec![("z", "C"), ("a", "B"), ("z", "A")], vec![vec!["A", "C"], vec!["B"]]),
        ("reasons given ascending", vec![("r", "A"), ("r", "B")], vec![vec!["A", "B"]]),
        ("reasons given descending", vec![("r", "B"), ("r", "A")], vec![vec!["A", "B"]]),
        ("a reason repeated", vec![("r", "X"), ("r", "X")], vec![vec!["X"]]),
    ] {
        let groups = group_reasons(pairs.into_iter().map(|(id, reason): (&str, &str)| (id.to_string(), reason.to_string())));
        assert_eq!(groups, expected, "{case}");
    }
}
