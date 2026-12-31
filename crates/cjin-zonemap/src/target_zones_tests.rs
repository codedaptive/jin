// codechi:test zut
use crate::{target_zones, Survey};
use cjin_cases::ZoneConfig;

#[test]
fn only_the_narrowest_test_target_supplies_zones() {
    let survey = Survey {
        zones: vec![
            ZoneConfig { name: "Core".into(), paths: vec!["Sources/Core".into()], shared: false },
            ZoneConfig { name: "Shop".into(), paths: vec!["Sources/Shop".into()], shared: false },
        ],
        test_units: ["Tests".into(), "Tests/Store".into()].into(),
        units: vec![
            ("Tests".into(), Some(vec!["Sources/Core".into()])),
            ("Tests/Store".into(), Some(vec!["Sources/Core".into(), "Sources/Shop".into()])),
            ("crates/app".into(), Some(vec!["Sources/Core".into()])),
        ],
        ..Survey::default()
    };
    for (file, expected) in [
        ("Tests/Price.swift", vec!["Core"]),
        ("Tests/Store/Checkout.swift", vec!["Core", "Shop"]),
        ("crates/app/tests/app.rs", vec![]),
    ] {
        assert_eq!(target_zones(&survey, file), expected.into_iter().map(String::from).collect(), "{file}");
    }
}
