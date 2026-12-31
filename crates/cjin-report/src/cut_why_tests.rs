// codechi:test zut
use crate::cut_why;

#[test]
fn cut_why_shows_ten_and_counts_the_rest() {
    let bounded = std::iter::once("py:a: 10 earlier lines (31 bytes) not shown".to_string())
        .chain((11..=60).map(|n| format!("l{n}"))).collect::<Vec<_>>().join("\n");
    for (why, expected) in [
        ((1..=12).map(|n| format!("r{n}")).collect::<Vec<_>>(), vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "and 2 more"]),
        ((1..=10).map(|n| format!("r{n}")).collect::<Vec<_>>(), vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10"]),
        (vec![bounded.clone()], vec![bounded.as_str()]),
    ] {
        assert_eq!(cut_why(&why), expected, "{why:?}");
    }
}
