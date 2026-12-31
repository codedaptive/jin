// codechi:test zut
use crate::{proposed_level, Survey};
use cjin_cases::ZoneConfig;

#[test]
fn a_target_alone_proposes_the_zone_unless_ting_counted_one_file() {
    let survey = Survey {
        zones: vec![ZoneConfig { name: "Core".into(), paths: vec!["Sources/Core".into(), "Tests/Core".into()], shared: false }],
        test_units: ["Tests/Core".into(), "Tests/Loose".into()].into(),
        units: vec![
            ("Sources/Core".into(), Some(vec![])),
            ("Tests/Core".into(), Some(vec!["Sources/Core".into()])),
            ("Tests/Loose".into(), Some(vec!["Sources/Core".into()])),
        ],
        used: [("Core".into(), ["Tests/Loose/New.swift".into()].into())].into(),
        own: [("Tests/Core/One.swift".into(), 1)].into(),
        ..Survey::default()
    };
    for (file, placed, expected) in [
        ("Tests/Core/Price.swift", false, "zit"),
        ("Tests/Core/One.swift", false, "zut"),
        ("Sources/Core/test.rs", false, "zut"),
        ("Tests/Loose/New.swift", true, "zit"),
    ] {
        assert_eq!(proposed_level(&survey, file, placed, "zut", "zit", "rit"), expected, "{file}");
    }
}
