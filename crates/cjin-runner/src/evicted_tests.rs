use super::evicted;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn evicted_keeps_newest_with_name_tiebreak_and_sorts_the_rest() {
    let made = [("b".to_owned(), UNIX_EPOCH), ("a".to_owned(), UNIX_EPOCH),
        ("z".to_owned(), UNIX_EPOCH + Duration::from_secs(2)),
        ("c".to_owned(), UNIX_EPOCH + Duration::from_secs(1))];
    for (keep, expected) in [(0, vec!["a", "b", "c", "z"]), (1, vec!["a", "b", "c"]),
        (2, vec!["a", "b"]), (3, vec!["a"]), (4, vec![])] {
        assert_eq!(evicted(&made, keep), expected, "keep {keep}");
    }
}
