use crate::reach::zone_of;
use crate::Survey;
use std::collections::BTreeSet;

pub fn target_zones(survey: &Survey, file: &str) -> BTreeSet<String> {
    let Some(folder) = survey.test_units.iter()
        .filter(|folder| cjin_cases::path_within(folder, file))
        .max_by_key(|folder| folder.len()) else { return BTreeSet::new() };
    survey.units.iter()
        .find_map(|(path, deps)| deps.as_ref().filter(|_| path == folder))
        .into_iter().flatten()
        .filter_map(|dep| zone_of(survey, dep))
        .collect()
}
