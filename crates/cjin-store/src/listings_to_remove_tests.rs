// codechi:test zut
use super::*;

#[test]
fn listings_to_remove_keeps_the_boundary_and_newer() {
    let at_limit: Vec<_> = (0..crate::KEPT_CODES)
        .map(|i| (format!("k{i:02}"), i as i64))
        .collect();
    let mut shuffled: Vec<_> = (0..crate::KEPT_CODES + 2)
        .map(|i| (format!("k{i:02}"), i as i64))
        .collect();
    shuffled.reverse();
    shuffled.rotate_left(1);
    let tied: Vec<_> = (0..crate::KEPT_CODES + 1)
        .map(|i| (format!("k{i:02}"), i.saturating_sub(1) as i64))
        .collect();
    for (name, listings, expected) in [
        ("at limit", at_limit, std::collections::BTreeSet::new()),
        ("shuffled", shuffled, std::collections::BTreeSet::from(["k00".into(), "k01".into()])),
        ("boundary tie", tied, std::collections::BTreeSet::new()),
    ] {
        assert_eq!(listings_to_remove(&listings), expected, "{name}");
    }
}
