// codechi:test zut
use super::ended_by_jin;

#[test]
fn an_end_is_counted_only_when_a_stop_preceded_the_own_limit() {
    for (name, requested, limit_first, expected) in [
        ("an own exit after a stop is counted", true, false, true),
        ("a stop after the own limit adds nothing", true, true, false),
        ("no request and no limit first", false, false, false),
        ("no request and the limit first", false, true, false),
    ] {
        assert_eq!(ended_by_jin(requested, limit_first), expected, "{name}");
    }
}
