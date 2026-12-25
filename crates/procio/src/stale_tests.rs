use crate::stale::ended_or_reused;
use crate::start::Start;

#[test]
fn stale_only_when_gone_or_started_later() {
    let cases = [
        ("gone", Start::Gone, 100, true),
        ("gone, maker's start unreadable", Start::Gone, u128::MAX, true),
        ("started later than the slack", Start::At(2_100_000_001), 100_000_000, true),
        ("started later within the slack", Start::At(2_100_000_000), 100_000_000, false),
        ("same start", Start::At(100), 100, false),
        ("started earlier", Start::At(99), 100, false),
        ("alive, maker's start unreadable", Start::At(101), u128::MAX, false),
        ("unknown", Start::Unknown, 0, false),
    ];
    for (name, start, started_by, expected) in cases {
        assert_eq!(ended_or_reused(start, started_by), expected, "{name}");
    }
}
