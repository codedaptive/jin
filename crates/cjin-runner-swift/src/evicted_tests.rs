use super::*;

#[test]
fn limits() {
    let all = ["d", "c", "b", "a"].map(|s| (s.into(), SystemTime::UNIX_EPOCH));
    for (keep, want) in [(5, vec![]), (3, vec!["a"]), (2, vec!["b", "a"])] {
        assert_eq!(evicted(&all, keep), want);
    }
}
