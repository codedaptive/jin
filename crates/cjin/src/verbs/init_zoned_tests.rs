// codechi:test zut
use super::init_zoned::zoned;
use cjin_cases::ZoneConfig;

#[test]
fn matches_whole_paths_and_descendants_only() {
    let zones = [ZoneConfig { name: "core".into(), paths: vec!["src".into()], shared: false }];
    for (file, expected) in [("src/a.py", true), ("src", true), ("lib/a.py", false), ("srcx/a.py", false)] {
        assert_eq!(zoned(&zones, file), expected, "{file}");
    }
}
