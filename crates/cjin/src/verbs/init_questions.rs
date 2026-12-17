use super::init_zoned::zoned;
use cjin_zonemap::Survey;
use std::collections::BTreeSet;

pub(crate) fn questions(survey: &Survey, tests: &BTreeSet<String>) -> Vec<(String, Vec<String>)> {
    let loose = tests.iter().filter(|f| !zoned(&survey.zones, f));
    let inside = survey.files.iter().filter(|f| zoned(&survey.zones, f));
    let loose_folders = super::init_own::folders(loose, inside);
    let mut questions = Vec::new();
    for zone in &survey.zones {
        let mut among: Vec<String> = survey.zones.iter().filter(|z| z.name != zone.name)
            .flat_map(|z| z.paths.iter().cloned()).collect();
        among.extend(loose_folders.iter().cloned());
        questions.push((zone.name.clone(), among));
    }
    questions
}
