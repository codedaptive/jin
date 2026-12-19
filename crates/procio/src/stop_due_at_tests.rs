use crate::stop_due_at::stop_due_at;

#[test]
fn first_request_allows_two_seconds_and_second_ends_grace() {
    for (requests, first, now, expected) in [
        (0, 0, 5_000_000_000, false),
        (1, 1_000_000_000, 2_999_000_000, false),
        (1, 1_000_000_000, 3_000_000_000, true),
        (2, 1_000_000_000, 1_100_000_000, true),
    ] {
        assert_eq!(stop_due_at(requests, first, now), expected, "{requests} requests at {now}");
    }
}
