use crate::beside::zones_used;
use crate::reach::zone_of;
use crate::{target_zones, Survey};

pub fn proposed_level<'a>(survey: &Survey, file: &str, placed: bool, lowest: &'a str, zone: &'a str, above: &'a str) -> &'a str {
    let used = zones_used(survey, file);
    let own = if placed { used.first().cloned() } else { zone_of(survey, file) };
    if (!placed && own.is_none()) || used.len() > usize::from(placed) {
        return above;
    }
    match survey.own.get(file).copied().unwrap_or(0) {
        0 if own.is_some_and(|name| target_zones(survey, file).contains(&name)) => zone,
        0 | 1 => lowest,
        _ => zone,
    }
}
