//! One zone per build unit.
use cjin_cases::ZoneConfig;

/// One zone per build unit of `units` (name, folder relative to the repository), named after the unit, sorted by
/// folder; and one line per unit left out: the unit at the repository's top (its folder holds every other), and a
/// unit inside another's folder (a path belongs to one zone). A name used twice gets the folder's last part added.
pub fn draft(units: &[(String, String)]) -> (Vec<ZoneConfig>, Vec<String>) {
    let mut units: Vec<(String, String)> = units.iter().map(|(n, f)| (n.clone(), f.trim_end_matches('/').to_string())).collect();
    units.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    units.dedup_by(|a, b| a.1 == b.1);
    let mut zones: Vec<ZoneConfig> = Vec::new();
    let mut left = Vec::new();
    for (name, folder) in &units {
        if folder.is_empty() {
            left.push(format!("{name} sits at the repository's top, so it is no zone: its files belong to the repository node."));
            continue;
        }
        if let Some(outer) = zones.iter().find(|z| z.paths.iter().any(|p| folder.starts_with(&format!("{p}/")))) {
            left.push(format!("{name} ({folder}) lies inside zone {}'s folder, so it belongs to that zone.", outer.name));
            continue;
        }
        let mut zone_name: String = name.chars().map(|c| if c.is_whitespace() { '-' } else { c }).collect();
        if zones.iter().any(|z| z.name == zone_name) {
            zone_name = format!("{zone_name}-{}", folder.rsplit('/').next().unwrap_or(folder));
        }
        zones.push(ZoneConfig { name: zone_name, paths: vec![folder.clone()], shared: false });
    }
    (zones, left)
}
