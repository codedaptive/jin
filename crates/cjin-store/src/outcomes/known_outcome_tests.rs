// codechi:test zut
use super::known_outcome;

#[test]
fn only_the_four_stored_outcomes_are_known() {
    for (outcome, expected) in [
        ("pass", true), ("fail", true), ("error", true), ("skipped", true),
        ("", false), ("bogus", false), ("Pass", false),
    ] {
        assert_eq!(known_outcome(outcome), expected, "{outcome:?}");
    }
}
