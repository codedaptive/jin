// codechi:test zut
use super::*;

#[test]
fn listings_to_remove_keeps_the_boundary_newer_and_held() {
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
    for (name, listings, held, expected) in [
        ("at limit", at_limit, BTreeSet::new(), BTreeSet::new()),
        ("shuffled", shuffled.clone(), BTreeSet::new(), BTreeSet::from(["k00".into(), "k01".into()])),
        ("boundary tie", tied, BTreeSet::new(), BTreeSet::new()),
        ("old held key", shuffled, BTreeSet::from(["k00".into()]), BTreeSet::from(["k01".into()])),
    ] {
        assert_eq!(listings_to_remove(&listings, &held), expected, "{name}");
    }
}
