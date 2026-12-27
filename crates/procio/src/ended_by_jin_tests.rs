// codechi:test zut
use super::ended_by_jin;

#[test]
fn only_an_end_jin_caused_or_one_with_no_own_status_after_a_request_is_counted() {
    for (name, stopped, own_status, requested, expected) in [
        ("stop cause, request", true, true, true, true),
        ("own exit status, request", false, true, true, false),
        ("no own status, request", false, false, true, true),
        ("stop cause, no request", true, true, false, false),
        ("no own status, no request", false, false, false, false),
        ("own status, no request", false, true, false, false),
    ] {
        assert_eq!(ended_by_jin(stopped, own_status, requested), expected, "{name}");
    }
}
