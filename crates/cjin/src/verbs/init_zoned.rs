pub(crate) fn zoned(zones: &[cjin_cases::ZoneConfig], file: &str) -> bool {
    zones.iter().any(|zone| zone.paths.iter().any(|p| cjin_cases::path_within(p, file)))
}
