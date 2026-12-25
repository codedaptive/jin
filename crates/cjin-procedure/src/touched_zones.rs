use crate::scope::within;
use cjin_cases::ZoneConfig;
use cjin_repo::FileStates;

pub(crate) fn touched_zones(zones: &[ZoneConfig], now: &FileStates, base: &FileStates, above_zones: bool) -> (Vec<String>, bool) {
    let changed: Vec<&String> = now.0.iter().filter(|(file, state)| base.0.get(*file) != Some(*state)).map(|(file, _)| file)
        .chain(base.0.keys().filter(|file| !now.0.contains_key(*file))).collect();
    let touched = zones.iter().filter(|zone| changed.iter().any(|file| within(&zone.paths, file)))
        .map(|zone| format!("zone:{}", zone.name)).collect();
    (touched, above_zones && !changed.is_empty())
}
