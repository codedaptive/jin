use crate::scope::within;
use cjin_cases::ZoneConfig;
use cjin_repo::FileStates;

pub(crate) fn touched_zones(zones: &[ZoneConfig], now: &FileStates, base: &FileStates, above_zones: bool) -> (Vec<String>, bool) {
    let changed = cjin_rows::changed_files(&base.0, &now.0);
    let touched = zones.iter().filter(|zone| changed.iter().any(|file| within(&zone.paths, file)))
        .map(|zone| format!("zone:{}", zone.name)).collect();
    (touched, above_zones && !changed.is_empty())
}
