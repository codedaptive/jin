//! Zones written as `jin.toml` tables.
use cjin_cases::ZoneConfig;

/// `zones` as `[[zone]]` tables, after one comment line saying where they came from.
pub fn zone_tables(zones: &[ZoneConfig]) -> String {
    let mut out = String::from("\n# Zones drafted by cjin init, one per build unit. Run cjin init again: it says which to merge and how.\n");
    for zone in zones {
        let paths: Vec<String> = zone.paths.iter().map(|p| format!("{p:?}")).collect();
        out.push_str(&format!("[[zone]]\nname = {:?}\npaths = [{}]\n\n", zone.name, paths.join(", ")));
    }
    out
}
