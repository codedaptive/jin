// codechi:test zut
use super::forgot_line;

#[test]
fn reports_only_observations_cleared() {
    for (count, expected) in [
        (0, "alpha has no result on this tree; nothing to forget."),
        (1, "forgot 1 observation of alpha."),
        (2, "forgot 2 observations of alpha."),
    ] {
        assert_eq!(forgot_line("alpha", count), expected, "count={count}");
    }
}
