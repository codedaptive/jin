use crate::Ask;
use cjin_cases::ZoneConfig;

pub(crate) fn call_scope(zones: &[ZoneConfig], ask: &Ask, visited: Option<(&[String], bool)>) -> Option<Option<Vec<String>>> {
    let named: Vec<String> = match (&ask.zone, visited) {
        (Some(zone), _) => vec![format!("zone:{zone}")],
        (None, None) => return None,
        (None, Some(_)) if ask.full => return Some(None),
        (None, Some((_, true))) => return Some(None),
        (None, Some((visited, false))) => visited.to_vec(),
    };
    Some(Some(zones.iter().filter(|zone| named.contains(&format!("zone:{}", zone.name))).flat_map(|zone| zone.paths.iter().cloned()).collect()))
}
