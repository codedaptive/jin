// codechi:test zut
use super::WatchDecision;

#[test]
fn stop_withdraws_even_listings_untouched_by_the_judgment() {
    let mut decision = WatchDecision {
        lost_listings: ["lost".into()].into(),
        listings: [("changed".into(), "a/input".into())].into(),
        changed: [("quiet".into(), "b/input".into())].into(),
        ..Default::default()
    };
    for (told, expected) in [(false, [true, true, false]), (true, [true, true, true])] {
        decision.told = told;
        assert_eq!(["lost", "changed", "quiet"].map(|id| decision.withdraw_listing(id)), expected, "told={told}");
    }
}
