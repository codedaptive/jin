use crate::windows::filetime_nanos::filetime_nanos;

#[test]
fn filetime_nanos_counts_from_the_unix_epoch() {
    let cases = [
        ("unix epoch", 116_444_736_000_000_000, 0),
        ("one tick later", 116_444_736_000_000_001, 100),
        ("2024-01-01T00:00:00Z", 133_485_408_000_000_000, 1_704_067_200_000_000_000),
        ("before the unix epoch", 5, 0),
    ];
    for (name, input, expected) in cases {
        assert_eq!(filetime_nanos(input), expected, "{name}");
    }
}
