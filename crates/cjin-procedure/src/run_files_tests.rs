use super::durations_by_file;

#[test]
fn sums_sources_per_file_and_saturates_only_the_overflowing_total() {
    let durations = durations_by_file([
        (("a".into(), "shared.rs".into()), 17),
        (("b".into(), "shared.rs".into()), 25),
        (("a".into(), "large.rs".into()), i64::MAX - 1),
        (("b".into(), "large.rs".into()), 2),
        (("a".into(), "single.rs".into()), 9),
    ].into());
    assert_eq!(durations, [
        ("shared.rs".into(), 42), ("large.rs".into(), i64::MAX), ("single.rs".into(), 9),
    ].into());
}
